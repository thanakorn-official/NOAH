#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! NOAH: one place to get, open and update the NOAH programs.

mod catalog;
mod hands;
mod hub;
mod installed;
mod money;
mod providers;
mod releases;
mod settings;
mod tray;

use hands::Hands;
use hub::{Hub, Overview};
use money::{Money, Report};
use noah_kit::selfupdate::{self, After, SelfUpdate, State};
use noah_kit::{HIDDEN_ARG, autostart, card, window};
use providers::Providers;
use providers::service::Unanswered;
use releases::Releases;
use serde::Serialize;
use settings::{Language, Settings, Theme};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const PRODUCT: &str = "NOAH";
const TRAY: &str = "noah";
/// Tells the window that KeepTang sent something.
pub const MONEY: &str = "noah://money";

/// What went wrong, as the window words it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    Offline,
    NotReleased,
    BadRelease,
    BadSignature,
    Disk,
    InstallFailed,
    UninstallFailed,
    InUse,
    SignOutFailed,
    NotInstalled,
    OpenFailed,
    Busy,
    NoWinget,
    BadKey,
    BadAddress,
    NoAnswer,
    NotAnApi,
    NotKeepTang,
    /// A program did not take NOAH's tools, or did not let go of them.
    HelperFailed,
}

type Answer<T = ()> = Result<T, Problem>;

#[tauri::command(async)]
fn overview(app: AppHandle, hub: tauri::State<'_, Hub>) -> Overview {
    hub.overview(app.package_info().version.to_string())
}

#[tauri::command]
async fn check_updates(app: AppHandle, hub: tauri::State<'_, Hub>) -> Answer {
    let updater = app.state::<SelfUpdate>();
    tokio::join!(
        hub.check(&app),
        updater.check(&app, hub.settings().update_noah)
    );
    Ok(())
}

#[tauri::command]
async fn install_program(app: AppHandle, hub: tauri::State<'_, Hub>, id: String) -> Answer {
    hub.install(&app, &id).await
}

/// Updates every program that has a newer version, one after the other, and NOAH itself last. Says which
/// did not work. Programs that are open are closed for it and opened again, unless `open_too` is false.
#[tauri::command]
async fn update_all(
    app: AppHandle,
    hub: tauri::State<'_, Hub>,
    open_too: bool,
) -> Answer<Vec<&'static str>> {
    let failed = hub.update_all(&app, open_too).await?;
    let updater = app.state::<SelfUpdate>();
    let newer = matches!(
        updater.state(),
        State::Available { .. } | State::Ready { .. }
    );
    // NOAH comes back without what it had to say.
    if newer && failed.is_empty() {
        updater.check(&app, true).await;
        updater.install(&app, After::Show);
    }
    Ok(failed)
}

#[tauri::command]
async fn uninstall_program(app: AppHandle, hub: tauri::State<'_, Hub>, id: String) -> Answer {
    hub.uninstall(&app, &id).await
}

/// Installs or updates several programs. Says which did not work.
#[tauri::command]
async fn install_programs(
    app: AppHandle,
    hub: tauri::State<'_, Hub>,
    ids: Vec<String>,
) -> Answer<Vec<&'static str>> {
    hub.install_many(&app, &ids).await
}

#[tauri::command]
async fn uninstall_programs(
    app: AppHandle,
    hub: tauri::State<'_, Hub>,
    ids: Vec<String>,
) -> Answer<Vec<&'static str>> {
    hub.uninstall_many(&app, &ids).await
}

#[tauri::command(async)]
fn open_program(id: String) -> Answer {
    hub::open(&id)
}

#[tauri::command(async)]
fn open_link(hub: tauri::State<'_, Hub>, id: String) -> Answer {
    installed::open_page(&hub.link(&id)?).map_err(|_| Problem::OpenFailed)
}

#[derive(Serialize)]
struct Qr {
    size: usize,
    /// Row by row, true for dark.
    dots: Vec<bool>,
}

#[tauri::command]
fn link_qr(hub: tauri::State<'_, Hub>, id: String) -> Answer<Qr> {
    let code = qrcode::QrCode::new(hub.link(&id)?).map_err(|_| Problem::BadRelease)?;
    Ok(Qr {
        size: code.width(),
        dots: code
            .to_colors()
            .into_iter()
            .map(|color| color == qrcode::Color::Dark)
            .collect(),
    })
}

#[tauri::command(async)]
fn set_auto_update(hub: tauri::State<'_, Hub>, ids: Vec<String>, on: bool) -> Answer {
    let programs = hub::chosen(&ids)?;
    hub.change_settings(|settings| {
        for program in programs {
            settings.auto_update.insert(program.id.clone(), on);
        }
    })
}

#[tauri::command(async)]
fn save_settings(
    app: AppHandle,
    hub: tauri::State<'_, Hub>,
    language: Language,
    theme: Theme,
    keep_running: bool,
    update_noah: bool,
    one_tray: bool,
) -> Answer {
    hub.change_settings(|settings| {
        *settings = Settings {
            language,
            theme,
            keep_running,
            update_noah,
            one_tray,
            auto_update: std::mem::take(&mut settings.auto_update),
            own_tray: std::mem::take(&mut settings.own_tray),
        };
    })?;
    tray::keep(&app);
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY), tray_menu(&app, language)) {
        let _ = tray.set_menu(Some(menu));
    }
    Ok(())
}

#[tauri::command(async)]
fn set_start_with_windows(on: bool) -> Answer {
    autostart::set(PRODUCT, on).map_err(|_| Problem::Disk)
}

#[tauri::command]
fn self_update_state(updater: tauri::State<'_, SelfUpdate>) -> State {
    updater.state()
}

/// Downloads the newer NOAH if it is not here yet, then restarts into it.
#[tauri::command]
async fn self_update_install(app: AppHandle, updater: tauri::State<'_, SelfUpdate>) -> Answer {
    updater.check(&app, true).await;
    updater.install(&app, After::Show);
    Ok(())
}

#[tauri::command]
fn providers(providers: tauri::State<'_, Providers>) -> providers::View {
    providers.view()
}

#[tauri::command]
async fn look_for_providers(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    fresh: bool,
) -> Answer {
    providers.look(&app).await;
    providers.read_usage(&app, fresh).await;
    Ok(())
}

#[tauri::command]
async fn install_cli(app: AppHandle, providers: tauri::State<'_, Providers>, id: String) -> Answer {
    providers.install(&app, &id).await
}

#[tauri::command(async)]
fn sign_in_cli(app: AppHandle, providers: tauri::State<'_, Providers>, id: String) -> Answer {
    providers.sign_in(&app, &id)
}

#[tauri::command]
async fn sign_out_cli(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    id: String,
) -> Answer {
    providers.sign_out(&app, &id).await
}

#[tauri::command]
async fn uninstall_cli(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    id: String,
) -> Answer {
    providers.uninstall(&app, &id).await
}

/// Adds an account to a program and opens its sign-in.
#[tauri::command]
async fn add_cli_account(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    id: String,
) -> Answer {
    providers.add_account(&app, &id).await
}

/// `account` is none for the program's own.
#[tauri::command]
async fn choose_cli_account(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    id: String,
    account: Option<String>,
) -> Answer {
    providers.choose_account(&app, &id, account).await
}

#[tauri::command]
async fn remove_cli_account(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    id: String,
    account: String,
) -> Answer {
    providers.remove_account(&app, &id, &account).await
}

#[tauri::command]
async fn connect_api(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    preset: Option<String>,
    name: String,
    url: String,
    key: String,
) -> Answer {
    providers
        .connect(preset.as_deref(), &name, &url, &key)
        .await?;
    providers.changed(&app);
    Ok(())
}

#[tauri::command(async)]
fn choose_api_model(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
    id: String,
    model: String,
) -> Answer {
    providers.choose_model(&id, &model)?;
    providers.changed(&app);
    Ok(())
}

#[tauri::command(async)]
fn prefer_api(app: AppHandle, providers: tauri::State<'_, Providers>, id: String) -> Answer {
    providers.prefer(&id)?;
    providers.changed(&app);
    Ok(())
}

#[tauri::command(async)]
fn disconnect_api(app: AppHandle, providers: tauri::State<'_, Providers>, id: String) -> Answer {
    providers.disconnect(&id)?;
    providers.changed(&app);
    Ok(())
}

/// Opens the page where a provider hands out keys.
#[tauri::command(async)]
fn open_key_page(id: String) -> Answer {
    let preset = providers::api::presets()
        .iter()
        .find(|preset| preset.id == id);
    let page = preset.and_then(|preset| preset.key_page.as_deref());
    installed::open_page(page.ok_or(Problem::OpenFailed)?).map_err(|_| Problem::OpenFailed)
}

#[tauri::command(async)]
fn money_report(money: tauri::State<'_, Money>, month: Option<String>) -> Option<Report> {
    money.report(month.as_deref())
}

/// Takes in the file KeepTang saves with "download my data".
#[tauri::command(async)]
fn money_import(app: AppHandle, money: tauri::State<'_, Money>, text: String) -> Answer {
    money.take(text.as_bytes())?;
    let _ = app.emit(MONEY, ());
    Ok(())
}

#[tauri::command(async)]
fn money_forget(app: AppHandle, money: tauri::State<'_, Money>) -> Answer {
    let forgotten = money.forget();
    let _ = app.emit(MONEY, ());
    forgotten
}

/// What can be asked about the money: id and name, the default first.
#[tauri::command]
async fn money_advisers(
    app: AppHandle,
    providers: tauri::State<'_, Providers>,
) -> Answer<Vec<(String, String)>> {
    providers.look_once(&app).await;
    Ok(providers::service::models(&providers).await)
}

/// Sends the sums of the last months and the question to the AI the user picked. The only way out for them.
#[tauri::command]
async fn money_ask(
    providers: tauri::State<'_, Providers>,
    hub: tauri::State<'_, Hub>,
    money: tauri::State<'_, Money>,
    month: String,
    question: String,
    adviser: String,
) -> Result<String, Unanswered> {
    let thai = hub.settings().language == Language::Th;
    let messages = money.question(&month, &question, thai);
    let messages = messages.ok_or(Unanswered::Provider(String::new()))?;
    providers::service::ask(&providers, &adviser, messages, &hub.data).await
}

fn show_window(app: &AppHandle) {
    let app = app.clone();
    // Not on the thread that handles events: making a webview there would wait for itself.
    tauri::async_runtime::spawn(async move {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            return;
        }
        let _ = window::open(|| {
            WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
                .title("NOAH")
                .inner_size(1160.0, 780.0)
                .min_inner_size(720.0, 540.0)
                // Ctrl with + and - enlarges the page, for eyes that need it.
                .zoom_hotkeys_enabled(true)
                .center()
                .build()
        });
    });
}

fn quit(app: &AppHandle) {
    if app.state::<Hub>().settings().update_noah {
        app.state::<SelfUpdate>().install_quietly(app, After::Quit);
    }
    app.exit(0);
}

fn tray_menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<tauri::Wry>> {
    let [open, check, quit] = match language {
        Language::Th => ["เปิด NOAH", "ตรวจหาอัปเดต", "ออกจาก NOAH"],
        Language::En => ["Open NOAH", "Check for updates", "Quit NOAH"],
    };
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", open, true, None::<&str>)?,
            &MenuItem::with_id(app, "check", check, true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", quit, true, None::<&str>)?,
        ],
    )
}

fn stand(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY)
        .icon(tauri::include_image!("icons/tray.png"))
        .tooltip("NOAH")
        .menu(&tray_menu(app, app.state::<Hub>().settings().language)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "check" => {
                show_window(app);
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = check_updates(app.clone(), app.state()).await;
                });
            }
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|icon, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                tray::click(icon.app_handle(), rect);
            }
        })
        .build(app)?;
    Ok(())
}

/// Where releases come from. A debug build can be pointed at a test server; the signature is checked
/// all the same.
fn sources() -> (String, String) {
    #[cfg(debug_assertions)]
    if let Ok(site) = std::env::var("NOAH_TEST_RELEASES") {
        return (site.clone(), site);
    }
    ("https://github.com".into(), "https://api.github.com".into())
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_window(app)
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .manage(SelfUpdate::default())
        .invoke_handler(tauri::generate_handler![
            card::card_fit,
            card::card_close,
            tray::tray_programs,
            tray::tray_tell,
            tray::tray_window,
            tray::set_own_tray,
            overview,
            check_updates,
            install_program,
            update_all,
            uninstall_program,
            install_programs,
            uninstall_programs,
            open_program,
            open_link,
            link_qr,
            set_auto_update,
            save_settings,
            set_start_with_windows,
            self_update_state,
            self_update_install,
            providers,
            look_for_providers,
            install_cli,
            sign_in_cli,
            sign_out_cli,
            uninstall_cli,
            add_cli_account,
            choose_cli_account,
            remove_cli_account,
            connect_api,
            choose_api_model,
            prefer_api,
            disconnect_api,
            open_key_page,
            money_report,
            money_import,
            money_forget,
            money_advisers,
            money_ask,
            hands::hands,
            hands::hands_history,
            hands::hands_allow,
            hands::hands_pick,
            hands::hands_undo,
            hands::pair_invite,
            hands::pair_join,
            hands::pair_remove,
            hands::helper_set
        ])
        .setup(|app| {
            let app = app.handle();
            let key = app.config().plugins.0["updater"]["pubkey"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let (site, api) = sources();
            let releases = Releases::new(&site, &api).map_err(|_| "no HTTPS client")?;
            let data = app.path().app_local_data_dir()?;
            app.manage(Providers::new(&data).map_err(|_| "no HTTPS client")?);
            app.manage(Money::new(&data));
            app.manage(Hands::open(app, &data));
            providers::service::start(app, &data);
            app.manage(Hub::new(releases, key, data));
            stand(app)?;
            app.manage(tray::Together::default());
            tray::keep(app);
            let hidden = std::env::args().any(|arg| arg == HIDDEN_ARG);
            if !(selfupdate::came_back_hidden(app) || hidden) {
                show_window(app);
            }
            hub::watch(app);
            selfupdate::watch(app, |app| app.state::<Hub>().settings().update_noah);
            Ok(())
        })
        .on_window_event(|window, event| {
            if card::on_window_event(window, event) {
                return;
            }
            if let WindowEvent::Destroyed = event {
                let app = window.app_handle();
                let settings = app.state::<Hub>().settings();
                if !settings.keep_running {
                    quit(app);
                } else if settings.update_noah {
                    app.state::<SelfUpdate>().install_quietly(app, After::Hide);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("NOAH could not start");
    app.run(|_, event| {
        // The last window closing is not the end: NOAH stays in the tray until "Quit".
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}
