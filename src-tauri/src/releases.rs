//! What is newest on GitHub, and getting it. A Windows program publishes the updater's `latest.json`
//! next to its installer; an Android one publishes an APK.

use crate::Problem;
use futures_util::StreamExt;
use minisign_verify::{PublicKey, Signature};
use reqwest::{Client, StatusCode};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

const TARGET: &str = "windows-x86_64";
/// No installer of ours comes near this; a longer download is not one.
const MAX_BYTES: u64 = 400 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub version: String,
    pub notes: String,
    pub url: String,
    /// Only a page to download from: the release has no signed installer NOAH could run.
    pub manual: bool,
    #[serde(skip)]
    pub signature: String,
}

pub struct Releases {
    client: Client,
    site: String,
    api: String,
}

#[derive(Deserialize)]
struct LatestJson {
    version: String,
    #[serde(default)]
    notes: Option<String>,
    platforms: HashMap<String, Platform>,
}

#[derive(Deserialize)]
struct Platform {
    signature: String,
    url: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

pub fn version(text: &str) -> Option<Version> {
    Version::parse(text.trim().trim_start_matches('v')).ok()
}

/// Whether `latest` is a newer version than `installed`. What cannot be read is never newer.
pub fn is_newer(latest: &str, installed: &str) -> bool {
    matches!((version(latest), version(installed)), (Some(latest), Some(installed)) if latest > installed)
}

impl Releases {
    pub fn new(site: &str, api: &str) -> Result<Self, Problem> {
        let client = Client::builder()
            .user_agent("NOAH")
            .connect_timeout(Duration::from_secs(15))
            .read_timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| Problem::Offline)?;
        Ok(Self {
            client,
            site: site.trim_end_matches('/').into(),
            api: api.trim_end_matches('/').into(),
        })
    }

    async fn json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T, Problem> {
        let answer = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| Problem::Offline)?;
        match answer.status() {
            status if status.is_success() => answer.json().await.map_err(|_| Problem::BadRelease),
            StatusCode::NOT_FOUND => Err(Problem::NotReleased),
            _ => Err(Problem::Offline),
        }
    }

    /// Files are taken from the program's own releases only.
    fn own_file(&self, repo: &str, url: &str) -> bool {
        url.starts_with(&format!("{}/{repo}/releases/download/", self.site)) && !url.contains("..")
    }

    pub async fn windows(&self, repo: &str) -> Result<Release, Problem> {
        let url = format!("{}/{repo}/releases/latest/download/latest.json", self.site);
        let mut latest: LatestJson = self.json(&url).await?;
        let platform = latest.platforms.remove(TARGET).ok_or(Problem::BadRelease)?;
        if version(&latest.version).is_none() || !self.own_file(repo, &platform.url) {
            return Err(Problem::BadRelease);
        }
        Ok(Release {
            version: latest.version.trim_start_matches('v').into(),
            notes: latest.notes.unwrap_or_default(),
            url: platform.url,
            manual: false,
            signature: platform.signature,
        })
    }

    /// What a Windows program has out: for NOAH to install, else only its page.
    pub async fn desktop(&self, repo: &str) -> Result<Release, Problem> {
        match self.windows(repo).await {
            // GitHub just answered, so this is no lost connection: without an account it only tells so
            // much an hour about pages, and nothing at all about a private repository.
            Err(Problem::NotReleased) => self.page(repo).await.map_err(|_| Problem::NotReleased),
            answer => answer,
        }
    }

    /// The release page of a program that does not publish for NOAH yet. NOAH shows its version and
    /// opens the page; it never runs a file from there.
    async fn page(&self, repo: &str) -> Result<Release, Problem> {
        let release = self.github(repo).await?;
        Ok(Release {
            version: release.tag_name.trim_start_matches('v').into(),
            notes: release.body.unwrap_or_default(),
            url: format!("{}/{repo}/releases/latest", self.site),
            manual: true,
            signature: String::new(),
        })
    }

    async fn github(&self, repo: &str) -> Result<GithubRelease, Problem> {
        self.json(&format!("{}/repos/{repo}/releases/latest", self.api))
            .await
    }

    pub async fn android(&self, repo: &str) -> Result<Release, Problem> {
        let release = self.github(repo).await?;
        let apk = release
            .assets
            .into_iter()
            .find(|asset| asset.name.ends_with(".apk"))
            .filter(|asset| self.own_file(repo, &asset.browser_download_url))
            .ok_or(Problem::BadRelease)?;
        Ok(Release {
            version: release.tag_name.trim_start_matches('v').into(),
            notes: release.body.unwrap_or_default(),
            url: apk.browser_download_url,
            manual: true,
            signature: String::new(),
        })
    }

    /// What a program for Windows and phones has out, and its APK. While a release has only the APK,
    /// which is so for a while after each one, that is what comes back, as something to get elsewhere.
    pub async fn desktop_and_phone(
        &self,
        repo: &str,
    ) -> (Result<Release, Problem>, Option<String>) {
        let (windows, android) = tokio::join!(self.windows(repo), self.android(repo));
        let apk = android.as_ref().ok().map(|release| release.url.clone());
        let release = match windows {
            Err(Problem::NotReleased) => android,
            answer => answer,
        };
        (release, apk)
    }

    pub async fn download(
        &self,
        url: &str,
        mut on_percent: impl FnMut(u8),
    ) -> Result<Vec<u8>, Problem> {
        let answer = self
            .client
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| Problem::Offline)?;
        let total = answer.content_length();
        if total.is_some_and(|total| total > MAX_BYTES) {
            return Err(Problem::BadRelease);
        }
        let mut bytes = Vec::new();
        let mut shown = None;
        let mut stream = answer.bytes_stream();
        while let Some(chunk) = stream.next().await {
            bytes.extend_from_slice(&chunk.map_err(|_| Problem::Offline)?);
            let got = bytes.len() as u64;
            if got > MAX_BYTES {
                return Err(Problem::BadRelease);
            }
            let percent = total.filter(|total| *total > 0).map_or(0, |total| {
                u8::try_from((got * 100 / total).min(100)).unwrap_or(100)
            });
            if shown != Some(percent) {
                shown = Some(percent);
                on_percent(percent);
            }
        }
        Ok(bytes)
    }
}

/// Checks that the file was signed with the NOAH key. Key and signature are base64 around minisign's
/// own text, the way Tauri writes them.
pub fn verify(key: &str, signature: &str, bytes: &[u8]) -> Result<(), Problem> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let text = |encoded: &str| {
        STANDARD
            .decode(encoded.trim())
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or(Problem::BadSignature)
    };
    let key = PublicKey::decode(&text(key)?).map_err(|_| Problem::BadSignature)?;
    let signature = Signature::decode(&text(signature)?).map_err(|_| Problem::BadSignature)?;
    key.verify(bytes, &signature, false)
        .map_err(|_| Problem::BadSignature)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine, engine::general_purpose::STANDARD};
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Answers each path with a status and a body, on a port of its own.
    fn server(routes: impl Fn(&str) -> Vec<(String, u16, Vec<u8>)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let site = format!("http://{}", listener.local_addr().unwrap());
        let routes = routes(&site);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut request = [0u8; 4096];
                let read = stream.read(&mut request).unwrap_or(0);
                let text = String::from_utf8_lossy(&request[..read]).into_owned();
                let path = text.split(' ').nth(1).unwrap_or("");
                let (status, body) = routes
                    .iter()
                    .find(|route| route.0 == path)
                    .map_or((404, &[][..]), |route| (route.1, &route.2[..]));
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body);
            }
        });
        site
    }

    fn releases(site: &str) -> Releases {
        Releases::new(site, site).unwrap()
    }

    fn latest(version: &str, url: &str) -> Vec<u8> {
        format!(
            r#"{{"version":"{version}","notes":"n","pub_date":"2026-12-24T00:00:00Z","platforms":{{"windows-x86_64":{{"signature":"s","url":"{url}"}}}}}}"#
        )
        .into_bytes()
    }

    #[test]
    fn only_a_readable_and_higher_version_is_newer() {
        assert!(is_newer("2.0.1", "2.0.0"));
        assert!(is_newer("v2.10.0", "2.9.9"));
        assert!(is_newer("2.0.0", "2.0.0-beta.1"));
        assert!(!is_newer("2.0.0", "2.0.0"));
        assert!(!is_newer("1.9.0", "2.0.0"));
        assert!(!is_newer("new", "2.0.0"));
        assert!(!is_newer("2.0.0", "1.0"));
    }

    #[tokio::test]
    async fn the_newest_windows_release_is_read() {
        let path = "/o/r/releases/latest/download/latest.json";
        let site = server(|site| {
            let url = format!("{site}/o/r/releases/download/v2.0.1/a.exe");
            vec![(path.into(), 200, latest("2.0.1", &url))]
        });
        let release = releases(&site).windows("o/r").await.unwrap();
        assert_eq!(release.version, "2.0.1");
        assert!(release.url.ends_with("/a.exe"));
    }

    #[tokio::test]
    async fn a_file_from_anywhere_else_is_refused() {
        let path = "/o/r/releases/latest/download/latest.json";
        for elsewhere in [
            "https://example.com/a.exe",
            "{site}/o/other/releases/download/v1.0.0/a.exe",
            "{site}/o/r/releases/download/../../../x/a.exe",
        ] {
            let site = server(|site| {
                vec![(
                    path.into(),
                    200,
                    latest("2.0.1", &elsewhere.replace("{site}", site)),
                )]
            });
            let answer = releases(&site).windows("o/r").await;
            assert_eq!(answer, Err(Problem::BadRelease), "{elsewhere}");
        }
    }

    #[tokio::test]
    async fn no_release_a_broken_one_and_no_network_are_told_apart() {
        let site = server(|_| {
            vec![
                (
                    "/o/bad/releases/latest/download/latest.json".into(),
                    200,
                    b"<html>".to_vec(),
                ),
                (
                    "/o/down/releases/latest/download/latest.json".into(),
                    503,
                    Vec::new(),
                ),
            ]
        });
        let releases = releases(&site);
        assert_eq!(releases.windows("o/none").await, Err(Problem::NotReleased));
        assert_eq!(releases.windows("o/bad").await, Err(Problem::BadRelease));
        assert_eq!(releases.windows("o/down").await, Err(Problem::Offline));
        let nobody = Releases::new("http://127.0.0.1:1", "http://127.0.0.1:1").unwrap();
        assert_eq!(nobody.windows("o/r").await, Err(Problem::Offline));
    }

    #[tokio::test]
    async fn a_page_github_will_not_tell_about_is_no_lost_connection() {
        let site = server(|_| {
            vec![
                ("/repos/o/private/releases/latest".into(), 403, Vec::new()),
                (
                    "/repos/o/page/releases/latest".into(),
                    200,
                    br#"{"tag_name":"v1.2.0","body":"n","assets":[]}"#.to_vec(),
                ),
            ]
        });
        let releases = releases(&site);
        let answer = releases.desktop("o/private").await;
        assert_eq!(answer, Err(Problem::NotReleased));
        assert!(releases.desktop("o/page").await.unwrap().manual);
        let nobody = Releases::new("http://127.0.0.1:1", "http://127.0.0.1:1").unwrap();
        assert_eq!(nobody.desktop("o/r").await, Err(Problem::Offline));
    }

    #[tokio::test]
    async fn the_apk_is_picked_among_the_files() {
        let site = server(|site| {
            let file = |name: &str| {
                format!(
                    r#"{{"name":"{name}","browser_download_url":"{site}/o/r/releases/download/v1.5.0/{name}"}}"#
                )
            };
            let body = format!(
                r#"{{"tag_name":"v1.5.0","body":null,"assets":[{},{}]}}"#,
                file("notes.txt"),
                file("app.apk")
            );
            vec![("/repos/o/r/releases/latest".into(), 200, body.into_bytes())]
        });
        let release = releases(&site).android("o/r").await.unwrap();
        assert_eq!(release.version, "1.5.0");
        assert!(release.url.ends_with("/app.apk"));
    }

    #[tokio::test]
    async fn the_phone_app_stands_in_only_while_there_is_none_for_windows() {
        let files = |status: Option<u16>| {
            server(move |site| {
                let file = |name| format!("{site}/o/r/releases/download/v1.5.0/{name}");
                let body = format!(
                    r#"{{"tag_name":"v1.5.0","assets":[{{"name":"a.apk","browser_download_url":"{}"}}]}}"#,
                    file("a.apk")
                );
                let mut routes =
                    vec![("/repos/o/r/releases/latest".into(), 200, body.into_bytes())];
                if let Some(status) = status {
                    let path = "/o/r/releases/latest/download/latest.json".into();
                    routes.push((path, status, latest("1.5.0", &file("a.exe"))));
                }
                routes
            })
        };
        let (release, apk) = releases(&files(Some(200))).desktop_and_phone("o/r").await;
        let release = release.unwrap();
        assert!(release.url.ends_with("a.exe") && !release.manual);
        assert!(apk.unwrap().ends_with("a.apk"));

        let (release, apk) = releases(&files(None)).desktop_and_phone("o/r").await;
        let release = release.unwrap();
        assert!(release.manual);
        assert_eq!(Some(release.url), apk);

        let (release, apk) = releases(&files(Some(503))).desktop_and_phone("o/r").await;
        assert_eq!(release, Err(Problem::Offline));
        assert!(apk.is_some());
    }

    #[tokio::test]
    async fn a_release_without_a_signed_installer_is_only_a_page() {
        let site = server(|_| {
            let body = br#"{"tag_name":"v0.1.0","body":"first","assets":[]}"#.to_vec();
            vec![("/repos/o/r/releases/latest".into(), 200, body)]
        });
        let releases = releases(&site);
        assert_eq!(releases.windows("o/r").await, Err(Problem::NotReleased));
        let page = releases.page("o/r").await.unwrap();
        assert_eq!((page.version.as_str(), page.manual), ("0.1.0", true));
        assert_eq!(page.url, format!("{site}/o/r/releases/latest"));
        assert_eq!(releases.page("o/none").await, Err(Problem::NotReleased));
    }

    #[tokio::test]
    async fn a_download_arrives_whole_and_reports_its_progress() {
        let body = vec![7u8; 300_000];
        let sent = body.clone();
        let site = server(move |_| vec![("/f".into(), 200, sent.clone())]);
        let mut seen = Vec::new();
        let got = releases(&site)
            .download(&format!("{site}/f"), |percent| seen.push(percent))
            .await
            .unwrap();
        assert_eq!(got, body);
        assert_eq!(seen.last(), Some(&100));
        let missing = releases(&site)
            .download(&format!("{site}/no"), |_| {})
            .await;
        assert_eq!(missing, Err(Problem::Offline));
    }

    #[test]
    fn only_the_signed_bytes_pass() {
        let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let sign = |pair: &minisign::KeyPair, bytes: &[u8]| {
            let signature = minisign::sign(None, &pair.sk, bytes, None, None).unwrap();
            STANDARD.encode(signature.into_string())
        };
        let key = STANDARD.encode(pair.pk.to_box().unwrap().into_string());
        let signature = sign(&pair, b"installer");
        assert_eq!(verify(&key, &signature, b"installer"), Ok(()));
        assert_eq!(
            verify(&key, &signature, b"changed"),
            Err(Problem::BadSignature)
        );
        assert_eq!(verify(&key, "", b"installer"), Err(Problem::BadSignature));
        let other = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let theirs = sign(&other, b"installer");
        assert_eq!(
            verify(&key, &theirs, b"installer"),
            Err(Problem::BadSignature)
        );
    }
}
