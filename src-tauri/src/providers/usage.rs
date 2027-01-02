//! How much of a plan is used, as the provider's own CLI reports it. None of these spends any of it.

use super::run::{self, Exe};
use chrono::{Datelike, Days, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use serde::Serialize;
use serde_json::Value;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

const LIMIT: Duration = Duration::from_secs(30);
/// No answer of a program is nearly as long.
const LONGEST: usize = 4 << 20;
const MONTH: u32 = 43_200;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    /// How long the window is: 300 for five hours, 10080 for a week.
    pub minutes: Option<u32>,
    /// The models it counts, when it is not all of them.
    pub scope: Option<String>,
    pub used_percent: u8,
    /// Milliseconds since 1970.
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Usage {
    pub plan: Option<String>,
    pub limits: Vec<Limit>,
}

fn percent(value: f64) -> u8 {
    value.clamp(0.0, 100.0).round() as u8
}

/// `/usage` is answered by Claude Code itself, without a model.
pub async fn claude(exe: &Exe) -> Option<Usage> {
    let args = [
        "-p",
        "/usage",
        "--output-format",
        "json",
        "--no-session-persistence",
    ];
    parse_claude(
        &run::output(exe, &args, LIMIT).await?.out,
        Local::now().naive_local(),
    )
}

fn parse_claude(json: &str, now: NaiveDateTime) -> Option<Usage> {
    let answer: Value = serde_json::from_str(json.trim()).ok()?;
    let limits: Vec<Limit> = answer["result"]
        .as_str()?
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(": ")?;
            let (minutes, name) = match name.strip_prefix("Current session") {
                Some(name) => (300, name),
                None => (10_080, name.strip_prefix("Current week")?),
            };
            let scope = name.trim().trim_matches(['(', ')']);
            let used = rest.split_once('%')?.0.trim().parse().ok()?;
            let resets = rest.split_once("resets ").and_then(|(_, text)| {
                let local = claude_time(text, now)?;
                Some(
                    Local
                        .from_local_datetime(&local)
                        .earliest()?
                        .timestamp_millis(),
                )
            });
            Some(Limit {
                minutes: Some(minutes),
                scope: (!scope.is_empty() && scope != "all models").then(|| scope.to_string()),
                used_percent: percent(used),
                resets_at: resets,
            })
        })
        .collect();
    (!limits.is_empty()).then_some(Usage { plan: None, limits })
}

/// `Dec 25, 1:50am (Asia/Bangkok)` or `3pm`, in this PC's time. The year is not said: it is the next
/// such day.
fn claude_time(text: &str, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let text = text.split(" (").next()?.trim();
    let (day, clock) = match text.split_once(", ") {
        Some((day, clock)) => (Some(day), clock),
        None => (None, text),
    };
    let (digits, afternoon) = match clock.strip_suffix("pm") {
        Some(digits) => (digits, true),
        None => (clock.strip_suffix("am")?, false),
    };
    let (hour, minute) = digits.split_once(':').unwrap_or((digits, "0"));
    let hour = hour.parse::<u32>().ok()? % 12 + if afternoon { 12 } else { 0 };
    let time = NaiveTime::from_hms_opt(hour, minute.parse().ok()?, 0)?;
    let Some(day) = day else {
        let today = now.date().and_time(time);
        return if today < now {
            today.checked_add_days(Days::new(1))
        } else {
            Some(today)
        };
    };
    let on = |year: i32| NaiveDate::parse_from_str(&format!("{day} {year}"), "%b %d %Y").ok();
    let this_year = on(now.year())?;
    let date = if this_year < now.date().checked_sub_days(Days::new(30))? {
        on(now.year() + 1)?
    } else {
        this_year
    };
    Some(date.and_time(time))
}

/// Codex tells it to programs that speak its app server's JSON lines, and whose account it is.
pub async fn codex(exe: &Exe) -> Option<(Usage, Option<String>)> {
    let ask = async {
        let mut child = run::quiet(exe, &["app-server"])
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut input = child.stdin.take()?;
        let version = env!("CARGO_PKG_VERSION");
        let lines = format!(
            "{{\"id\":1,\"method\":\"initialize\",\"params\":{{\"clientInfo\":{{\"name\":\"noah\",\"version\":\"{version}\"}}}}}}\n\
             {{\"method\":\"initialized\"}}\n{{\"id\":2,\"method\":\"account/read\",\"params\":{{\"refreshToken\":false}}}}\n\
             {{\"id\":3,\"method\":\"account/rateLimits/read\"}}\n"
        );
        input.write_all(lines.as_bytes()).await.ok()?;
        let mut answers = BufReader::new(child.stdout.take()?).lines();
        let (mut name, mut usage) = (None, None);
        // `input` stays open until here: the server ends with it.
        while name.is_none() || usage.is_none() {
            let line = answers.next_line().await.ok()??;
            let answer: Value = serde_json::from_str(&line).unwrap_or_default();
            if answer["id"] == 2 {
                let email = answer["result"]["account"]["email"].as_str();
                name = Some(email.map(String::from));
            } else if answer["id"] == 3 {
                usage = Some(parse_codex(&answer["result"]["rateLimits"]));
            }
        }
        drop(input);
        Some((usage??, name?))
    };
    tokio::time::timeout(LIMIT, ask).await.ok()?
}

fn parse_codex(limits: &Value) -> Option<Usage> {
    let windows = ["primary", "secondary"].map(|name| &limits[name]);
    let usage = Usage {
        plan: limits["planType"].as_str().map(String::from),
        limits: windows
            .into_iter()
            .filter_map(|window| {
                Some(Limit {
                    minutes: window["windowDurationMins"]
                        .as_u64()
                        .and_then(|n| n.try_into().ok()),
                    scope: None,
                    used_percent: percent(window["usedPercent"].as_f64()?),
                    resets_at: window["resetsAt"].as_i64().map(|seconds| seconds * 1000),
                })
            })
            .collect(),
    };
    (usage.plan.is_some() || !usage.limits.is_empty()).then_some(usage)
}

pub async fn antigravity(exe: &Exe) -> Option<Usage> {
    parse_antigravity(
        &run::output(exe, &["usage", "--output-format", "json"], LIMIT)
            .await?
            .out,
    )
}

fn parse_antigravity(json: &str) -> Option<Usage> {
    let answer: Value = serde_json::from_str(json.trim()).ok()?;
    let mut limits = Vec::new();
    for group in answer["command"]["data"]["groups"].as_array()? {
        for bucket in group["buckets"].as_array().into_iter().flatten() {
            let Some(left) = bucket["remaining_fraction"].as_f64() else {
                continue;
            };
            let resets = bucket["reset_time"].as_str();
            let resets = resets.and_then(|time| chrono::DateTime::parse_from_rfc3339(time).ok());
            limits.push(Limit {
                minutes: match bucket["window"].as_str() {
                    Some("weekly") => Some(10_080),
                    Some("daily") => Some(1_440),
                    Some("5h") => Some(300),
                    _ => None,
                },
                scope: group["name"].as_str().map(String::from),
                used_percent: percent((1.0 - left) * 100.0),
                resets_at: resets.map(|time| time.timestamp_millis()),
            });
        }
    }
    (!limits.is_empty()).then_some(Usage { plan: None, limits })
}

/// Copilot tells it to programs that start it as a server, the way GitHub's own SDK does.
pub async fn copilot(exe: &Exe) -> Option<Usage> {
    let args = [
        "--headless",
        "--no-auto-update",
        "--log-level",
        "none",
        "--stdio",
    ];
    let ask = async {
        let mut child = run::quiet(exe, &args)
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut input = child.stdin.take()?;
        let question = r#"{"jsonrpc":"2.0","id":1,"method":"account.getQuota","params":{}}"#;
        let message = format!("Content-Length: {}\r\n\r\n{question}", question.len());
        input.write_all(message.as_bytes()).await.ok()?;
        let mut answers = BufReader::new(child.stdout.take()?);
        loop {
            let answer = message_from(&mut answers).await?;
            if answer["id"] == 1 && answer["method"].is_null() {
                // `input` stays open until here: the server ends with it.
                drop(input);
                return parse_copilot(&answer["result"]);
            }
        }
    };
    tokio::time::timeout(LIMIT, ask).await.ok()?
}

/// One message of those that say their length first.
async fn message_from(from: &mut (impl AsyncBufRead + Unpin)) -> Option<Value> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if from.read_line(&mut line).await.ok()? == 0 {
            return None;
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse::<usize>().ok();
        }
    }
    let mut body = vec![0; length.filter(|length| *length <= LONGEST)?];
    from.read_exact(&mut body).await.ok()?;
    serde_json::from_slice(&body).ok()
}

/// Newer ones have `meters`, all have the monthly `quotaSnapshots`. What is unlimited has nothing to show.
fn parse_copilot(answer: &Value) -> Option<Usage> {
    let months = answer["quotaSnapshots"].as_object();
    let month = |id: &str| months.and_then(|months| months.get(id));
    let meters = answer["meters"].as_array().filter(|all| !all.is_empty());
    let mut limits = Vec::new();
    let mut add = |id: &str, left: &Value, resets: &Value, minutes: Option<u32>| {
        // Suggestions while typing in an editor: the CLI has none. And what the plan has nothing of is not used up.
        let none = month(id).is_some_and(|month| month["entitlementRequests"] == 0);
        if id == "completions" || none {
            return;
        }
        let Some(left) = left.as_f64() else { return };
        limits.push(Limit {
            minutes,
            scope: copilot_scope(id),
            used_percent: percent(100.0 - left),
            resets_at: resets.as_str().and_then(moment),
        });
    };
    if let Some(meters) = meters {
        for meter in meters.iter().filter(|meter| meter["unlimited"] != true) {
            let Some(id) = meter["id"].as_str() else {
                continue;
            };
            let length = meter["windowDuration"].as_str().and_then(minutes_of);
            let length = length.or_else(|| month(id).map(|_| MONTH));
            add(id, &meter["percentRemaining"], &meter["resetsAt"], length);
        }
    } else {
        for (id, month) in months.into_iter().flatten() {
            if month["isUnlimitedEntitlement"] != true {
                let left = &month["remainingPercentage"];
                add(id, left, &month["resetDate"], Some(MONTH));
            }
        }
    }
    // The requests that the plan is about come first.
    limits.sort_by_key(|limit| limit.scope.is_some());
    (!limits.is_empty()).then_some(Usage { plan: None, limits })
}

fn copilot_scope(id: &str) -> Option<String> {
    if id == "premium_interactions" {
        return None;
    }
    let words = id.replace("ai_", "AI_").replace('_', " ");
    let mut letters = words.chars();
    let first = letters.next()?;
    Some(first.to_uppercase().chain(letters).collect())
}

/// A time, or the day on which it is.
fn moment(text: &str) -> Option<i64> {
    if let Ok(time) = chrono::DateTime::parse_from_rfc3339(text) {
        return Some(time.timestamp_millis());
    }
    let day = text.parse::<NaiveDate>().ok()?;
    Some(day.and_time(NaiveTime::MIN).and_utc().timestamp_millis())
}

/// The length of a window as ISO 8601 writes it: P1M, P1W, PT5H.
fn minutes_of(text: &str) -> Option<u32> {
    let rest = text.strip_prefix('P')?;
    let (rest, hours) = match rest.strip_prefix('T') {
        Some(rest) => (rest, true),
        None => (rest, false),
    };
    let (at, unit) = rest.char_indices().last()?;
    let each = match (unit, hours) {
        ('M', false) => MONTH,
        ('W', false) => 10_080,
        ('D', false) => 1_440,
        ('H', true) => 60,
        ('M', true) => 1,
        _ => return None,
    };
    rest[..at].parse::<u32>().ok()?.checked_mul(each)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn claude_codes_text_is_read() {
        let text = "You are using your subscription\n\nCurrent session: 44% used · 2h 58m of 5h · resets Dec 25, 1:50am (Asia/Bangkok)\nCurrent week (all models): 15% used · day 1 of 7 · resets Dec 31, 3am (Asia/Bangkok)\nCurrent week (Opus): 100% used\n\nLast 24h: 9% of things";
        let usage = parse_claude(
            &json!({ "result": text }).to_string(),
            at("2026-12-24 23:00"),
        )
        .unwrap();
        let seen: Vec<_> = usage
            .limits
            .iter()
            .map(|l| {
                (
                    l.minutes,
                    l.scope.as_deref(),
                    l.used_percent,
                    l.resets_at.is_some(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                (Some(300), None, 44, true),
                (Some(10_080), None, 15, true),
                (Some(10_080), Some("Opus"), 100, false)
            ]
        );
        // An answer from a model, or no quota: nothing is made up.
        assert_eq!(
            parse_claude(r#"{"result":"Hello"}"#, at("2026-12-24 23:00")),
            None
        );
        assert_eq!(parse_claude("Not signed in", at("2026-12-24 23:00")), None);
    }

    #[test]
    fn claude_codes_times_find_their_day_and_year() {
        let now = at("2026-12-24 23:00");
        for (text, wanted) in [
            ("Dec 25, 1:50am (Asia/Bangkok)", "2026-12-25 01:50"),
            ("Jan 2, 12pm (Asia/Bangkok)", "2027-01-02 12:00"),
            ("11:30pm", "2026-12-24 23:30"),
            ("12am", "2026-12-25 00:00"),
        ] {
            assert_eq!(claude_time(text, now), Some(at(wanted)), "{text}");
        }
        assert_eq!(claude_time("Mon 9am", now), None);
    }

    #[test]
    fn copilot_is_read() {
        let limit = |scope: Option<&str>, minutes, used_percent, resets_at| Limit {
            minutes,
            scope: scope.map(String::from),
            used_percent,
            resets_at,
        };
        let snapshot = |all: bool, has: i64, left: f64| {
            json!({ "isUnlimitedEntitlement": all, "entitlementRequests": has, "usedRequests": 1,
                "remainingPercentage": left, "overage": 0, "resetDate": "2027-02-01T00:00:00Z" })
        };
        let february = Some(1_801_440_000_000);
        let old = json!({ "quotaSnapshots": { "chat": snapshot(false, 50, 90.0), "completions": snapshot(false, 2000, 0.0),
            "premium_interactions": snapshot(false, 300, 37.6) } });
        let expected = [
            limit(None, Some(43_200), 62, february),
            limit(Some("Chat"), Some(43_200), 10, february),
        ];
        assert_eq!(parse_copilot(&old).unwrap().limits, expected);
        let paid = json!({ "meters": [
                { "id": "chat", "unlimited": true, "percentRemaining": null },
                { "id": "premium_interactions", "unlimited": false, "percentRemaining": -4.0, "resetsAt": "2027-02-01" },
                { "id": "ai_credits", "unlimited": false, "percentRemaining": 80, "windowDuration": "P1W" },
                { "id": "other", "unlimited": false, "percentRemaining": null }],
            "quotaSnapshots": { "chat": snapshot(true, -1, 100.0), "premium_interactions": snapshot(false, 300, -4.0) } });
        let expected = [
            limit(None, Some(43_200), 100, february),
            limit(Some("AI credits"), Some(10_080), 20, None),
        ];
        assert_eq!(parse_copilot(&paid).unwrap().limits, expected);
        let nothing = json!({ "meters": [], "quotaSnapshots": { "chat": snapshot(true, -1, 100.0),
            "premium_interactions": snapshot(false, 0, 0.0) } });
        assert_eq!(parse_copilot(&nothing), None);
        assert_eq!(parse_copilot(&Value::Null), None);
        let lengths = ["P1M", "PT5H", "P7D", "P", "", "PT1Q"].map(minutes_of);
        assert_eq!(
            lengths,
            [Some(43_200), Some(300), Some(10_080), None, None, None]
        );
    }

    #[tokio::test]
    async fn messages_say_their_length_first() {
        let text = "Content-Length: 8\r\n\r\n{\"id\":1}content-length: 11\r\nX: y\r\n\r\n{\"a\":\"\u{e01}\"}";
        let mut from = text.as_bytes();
        assert_eq!(message_from(&mut from).await, Some(json!({ "id": 1 })));
        assert_eq!(
            message_from(&mut from).await,
            Some(json!({ "a": "\u{e01}" }))
        );
        assert_eq!(message_from(&mut from).await, None);
        let mut long = "Content-Length: 99999999999\r\n\r\n{}".as_bytes();
        assert_eq!(message_from(&mut long).await, None);
    }

    #[test]
    fn codex_and_antigravity_are_read() {
        let codex = parse_codex(&json!({ "planType": "go", "secondary": null,
            "primary": { "usedPercent": 100, "windowDurationMins": 43200, "resetsAt": 1_799_691_216 } })).unwrap();
        assert_eq!(codex.plan.as_deref(), Some("go"));
        assert_eq!(
            codex.limits,
            [Limit {
                minutes: Some(43_200),
                scope: None,
                used_percent: 100,
                resets_at: Some(1_799_691_216_000)
            }]
        );
        assert_eq!(parse_codex(&Value::Null), None);
        let agy = json!({ "command": { "data": { "groups": [{ "name": "Gemini Models", "buckets": [
            { "window": "weekly", "remaining_fraction": 0.75, "reset_time": "2026-12-31T06:38:51Z" }] }] } } });
        let agy = parse_antigravity(&agy.to_string()).unwrap();
        assert_eq!(
            (agy.limits[0].used_percent, agy.limits[0].resets_at),
            (25, Some(1_798_699_131_000))
        );
    }
}
