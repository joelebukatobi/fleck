//! The COSMIC panel applet, run via `fleck --applet`: a single icon in the
//! panel. Clicking it asks the running `fleck` instance
//! (`io.github.joelebukatobi.Fleck` on the session bus) to show its notes
//! list window; if nothing owns that name, it starts `fleck` (itself, with
//! no `--applet` flag). Right-clicking opens a menu: a new note, showing or
//! hiding every note at once, the open notes by name, and Quit - see
//! docs/ux.md "Panel applet".
//!
//! Formerly the separate `cosmic-ext-applet-fleck` binary/crate; merged into
//! `fleck` so only one binary (and one statically-linked copy of libcosmic)
//! ships. Entered from `main()` via `run()`, before any of the app's own
//! startup (data-dir migration, D-Bus name acquisition, note store, window
//! state) runs.

use std::time::Duration;

use cosmic::app::{Core, Task};
use cosmic::applet::token::subscription::{
    activation_token_subscription, TokenRequest, TokenUpdate,
};
use cosmic::Element;

use crate::icons;

/// Separate from Fleck's own id (`io.github.joelebukatobi.Fleck`) - this is a
/// different program, even though it now lives in the same binary.
const APP_ID: &str = "io.github.joelebukatobi.FleckApplet";

/// The name Fleck owns on the session bus while it is running.
const APP_NAME: &str = "io.github.joelebukatobi.Fleck";

/// Mirrors `main.rs`'s `RELAUNCH_TIMEOUT`: long enough for a normal D-Bus
/// round trip, short enough that a wedged Fleck doesn't freeze the panel.
const CLICK_TIMEOUT: Duration = Duration::from_secs(3);

/// Client-side view of the `io.github.joelebukatobi.Fleck` service. Mirrors
/// the (private) `Fleck` proxy trait in `main.rs`, trimmed to the one method
/// this applet calls - not shared from there because that copy isn't `pub`
/// and a four-line proxy trait isn't worth threading a shared export through
/// for.
#[zbus::proxy(
    default_service = "io.github.joelebukatobi.Fleck",
    default_path = "/io/github/joelebukatobi/Fleck",
    interface = "io.github.joelebukatobi.Fleck"
)]
/// Every call is `no_autostart`. Fleck ships a D-Bus service file so the
/// session can start it on demand, which means an ordinary call *launches*
/// Fleck - so merely asking which notes exist, to fill the menu, opened
/// Fleck's window and stole the focus the menu had just taken. The applet
/// starts Fleck itself, deliberately, when an action needs it.
trait Fleck {
    #[zbus(no_autostart)]
    fn show_list(&self, activation_token: &str) -> zbus::Result<()>;
    /// Each note's uuid, its name, and whether it is on screen.
    #[zbus(no_autostart)]
    fn list_notes(&self) -> zbus::Result<Vec<(String, String, bool)>>;
    #[zbus(no_autostart)]
    fn show_note(&self, uuid: &str) -> zbus::Result<bool>;
    #[zbus(no_autostart)]
    fn new_note(&self) -> zbus::Result<String>;
    /// Shows every note, or hides every note - whichever the running Fleck
    /// decides from what is currently visible.
    #[zbus(no_autostart)]
    fn toggle_all(&self) -> zbus::Result<bool>;
    #[zbus(no_autostart)]
    fn quit(&self) -> zbus::Result<()>;
}

/// What `try_show_list` learned, in a form `handle_click` can act on
/// without re-inspecting a `zbus::Error`.
enum ShowListOutcome {
    Shown,
    /// Nothing owns the well-known name - Fleck isn't running.
    NotRunning,
    /// Some other failure (session bus unreachable, call timed out, Fleck
    /// answered with an error): not our job to second-guess, just log it.
    Failed(String),
}

/// True when `err` means "nothing owns `io.github.joelebukatobi.Fleck`" -
/// the one condition that should make the applet start Fleck itself, as
/// opposed to any other failure (session bus down, call timed out, Fleck
/// replied with an error), which just gets logged.
fn is_not_running(err: &zbus::fdo::Error) -> bool {
    matches!(
        err,
        zbus::fdo::Error::ServiceUnknown(_) | zbus::fdo::Error::NameHasNoOwner(_)
    )
}

async fn try_show_list(token: String) -> ShowListOutcome {
    let connection = match zbus::Connection::session().await {
        Ok(c) => c,
        Err(e) => return ShowListOutcome::Failed(e.to_string()),
    };
    let proxy = match FleckProxy::new(&connection).await {
        Ok(p) => p,
        Err(e) => return ShowListOutcome::Failed(e.to_string()),
    };
    match tokio::time::timeout(CLICK_TIMEOUT, proxy.show_list(&token)).await {
        Ok(Ok(())) => ShowListOutcome::Shown,
        Ok(Err(e)) => {
            let fdo_err = zbus::fdo::Error::from(e);
            if is_not_running(&fdo_err) {
                ShowListOutcome::NotRunning
            } else {
                ShowListOutcome::Failed(fdo_err.to_string())
            }
        }
        Err(_) => ShowListOutcome::Failed(format!(
            "the running instance did not respond within {}s - it may be stuck",
            CLICK_TIMEOUT.as_secs()
        )),
    }
}

/// Builds the command that starts the app: this same executable
/// (`std::env::current_exe()`), with no `--applet` flag, so it runs as the
/// app rather than re-entering the applet.
fn app_command() -> std::io::Result<std::process::Command> {
    let exe = std::env::current_exe()?;
    // ...unless that file is gone. A rebuild replaces the binary, so a
    // long-running applet's own path can point at an inode that no longer
    // exists, and starting it fails with "No such file or directory". `fleck`
    // on PATH is the installed name and is what a user's applet would run
    // anyway.
    if exe.is_file() {
        Ok(std::process::Command::new(exe))
    } else {
        Ok(std::process::Command::new("fleck"))
    }
}

/// Spawns the app (this executable, no `--applet`) detached from the
/// applet's process group - it must keep running if the applet exits - and
/// reaps it on a background thread so it never lingers as a zombie. The
/// thread only waits on the child; it does not block the applet's UI.
fn spawn_app() {
    spawn_app_with_token("");
}

/// Starts the app, handing on the compositor's activation token so the window
/// it opens is allowed to take focus. Without one, a window opened from a
/// panel click can come up behind what you were looking at.
fn spawn_app_with_token(token: &str) {
    let mut command = match app_command() {
        Ok(command) => command,
        Err(e) => {
            tracing::error!("couldn't determine own path: {e}");
            return;
        }
    };
    if !token.is_empty() {
        command.env("XDG_ACTIVATION_TOKEN", token);
        command.env("DESKTOP_STARTUP_ID", token);
    }
    match command.spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(e) => {
            tracing::error!("failed to start the app: {e}");
        }
    }
}

/// One of the things the right-click menu can ask Fleck to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    NewNote,
    ToggleAll,
    Quit,
}

/// Runs a menu action against the running Fleck. Starting Fleck first when it
/// is not running only makes sense for the actions that want it there: asking
/// a Fleck that has already gone to quit is done.
async fn handle_menu(action: MenuAction, uuid: Option<String>) {
    let Some(proxy) = proxy().await else {
        if action != MenuAction::Quit {
            spawn_app();
        }
        return;
    };
    let call = async {
        match (action, &uuid) {
            (MenuAction::NewNote, _) => proxy.new_note().await.map(|_| ()),
            (MenuAction::ToggleAll, _) => proxy.toggle_all().await.map(|_| ()),
            (MenuAction::Quit, _) => proxy.quit().await,
        }
    };
    match tokio::time::timeout(CLICK_TIMEOUT, call).await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            let error = zbus::fdo::Error::from(error);
            if is_not_running(&error) {
                if action != MenuAction::Quit {
                    spawn_app();
                }
            } else {
                tracing::warn!("{action:?} failed: {error}");
            }
        }
        Err(_) => tracing::warn!("{action:?} timed out"),
    }
}

/// Shows the note with `uuid`, the one menu action that names a note.
async fn handle_show_note(uuid: String) {
    let Some(proxy) = proxy().await else {
        return;
    };
    match tokio::time::timeout(CLICK_TIMEOUT, proxy.show_note(&uuid)).await {
        Ok(Ok(_)) => {}
        Ok(Err(error)) => tracing::warn!("ShowNote failed: {error}"),
        Err(_) => tracing::warn!("ShowNote timed out"),
    }
}

/// Room around the items, so the rounded highlight sits inside the popup's
/// own edge rather than against it.
const MENU_PADDING: u16 = 4;
/// The width libcosmic gives every applet popup. Fleck's menu is that wide
/// too: a narrower one left the panel's own frame showing around it, and
/// every other applet on the panel is this width.
const POPUP_WIDTH: u32 = 360;
/// How tall it may grow: four fixed items plus `MENU_NOTES` named ones.
const MENU_HEIGHT: u16 = 360;

/// Space above and below an item's label, so the highlight behind it is a band
/// rather than a hug.
const MENU_ITEM_PADDING_Y: u16 = 8;
/// Space at the sides of an item's label.
const MENU_ITEM_PADDING_X: u16 = 12;

/// How many notes the menu lists: the most recent few, not the drawer.
const MENU_NOTES: usize = 5;

/// The notes a running Fleck knows about, for the menu. An empty list is what
/// a menu with no notes in it looks like, which is also what you get when
/// Fleck is not running at all.
async fn list_notes() -> Vec<(String, String, bool)> {
    let Some(proxy) = proxy().await else {
        return Vec::new();
    };
    match tokio::time::timeout(CLICK_TIMEOUT, proxy.list_notes()).await {
        // Fleck answers most recently edited first, so this is the latest few.
        Ok(Ok(mut notes)) => {
            notes.truncate(MENU_NOTES);
            notes
        }
        Ok(Err(error)) => {
            tracing::debug!("ListNotes failed: {error}");
            Vec::new()
        }
        Err(_) => {
            tracing::warn!("ListNotes timed out");
            Vec::new()
        }
    }
}

/// Whether Fleck is running, and word of it starting or stopping.
///
/// The icon is an indicator, not a launcher: it is in the panel while Fleck
/// is, and gone when Fleck quits. The bus is the one thing that knows -
/// `io.github.joelebukatobi.Fleck` has an owner exactly while Fleck is up -
/// so this asks once and then listens, rather than polling.
fn watch_fleck() -> cosmic::iced::Subscription<bool> {
    use cosmic::iced::futures::{SinkExt, StreamExt};
    use cosmic::iced::stream;

    cosmic::iced::Subscription::run_with("fleck-running", |_: &&str| {
        stream::channel(
            4,
            |mut output: cosmic::iced::futures::channel::mpsc::Sender<bool>| async move {
                let Ok(connection) = zbus::Connection::session().await else {
                    let _ = output.send(false).await;
                    std::future::pending::<()>().await;
                    unreachable!("the stream is kept alive by the pending future");
                };
                let Ok(dbus) = zbus::fdo::DBusProxy::new(&connection).await else {
                    let _ = output.send(false).await;
                    std::future::pending::<()>().await;
                    unreachable!("the stream is kept alive by the pending future");
                };
                let name = zbus::names::BusName::try_from(APP_NAME).expect("a valid bus name");
                let running = dbus.name_has_owner(name.clone()).await.unwrap_or(false);
                let _ = output.send(running).await;

                let Ok(mut changes) = dbus.receive_name_owner_changed().await else {
                    std::future::pending::<()>().await;
                    unreachable!("the stream is kept alive by the pending future");
                };
                while let Some(change) = changes.next().await {
                    let Ok(args) = change.args() else { continue };
                    if args.name().as_str() != APP_NAME {
                        continue;
                    }
                    let _ = output.send(args.new_owner().is_some()).await;
                }
                std::future::pending::<()>().await;
                unreachable!("the stream is kept alive by the pending future");
            },
        )
    })
}

/// A proxy onto the running Fleck, or `None` if the session bus or the proxy
/// itself could not be reached - which includes Fleck not running.
async fn proxy() -> Option<FleckProxy<'static>> {
    let connection = zbus::Connection::session().await.ok()?;
    FleckProxy::new(&connection).await.ok()
}

async fn handle_click(token: String) {
    match try_show_list(token.clone()).await {
        ShowListOutcome::Shown => {}
        ShowListOutcome::NotRunning => spawn_app_with_token(&token),
        ShowListOutcome::Failed(msg) => {
            tracing::warn!("ShowList failed: {msg}");
        }
    }
}

pub struct FleckApplet {
    core: Core,
    /// The right-click menu's window, while it is open.
    popup: Option<cosmic::iced::window::Id>,
    /// The notes the menu lists, as of the right-click that opened it.
    notes: Vec<(String, String, bool)>,
    /// Whether that right-click found any note on screen, which is what tells
    /// the menu to offer Hide rather than Show.
    anything_visible: bool,
    /// Whether Fleck is running. The icon is in the panel only while it is.
    running: bool,
    /// How the applet asks the compositor for an activation token. A click
    /// without one cannot bring Fleck's window forward; Wayland only lets a
    /// window take focus when something that already has it says so.
    tokens: Option<cosmic::cctk::sctk::reexports::calloop::channel::Sender<TokenRequest>>,
}

#[derive(Clone, Debug)]
pub enum Message {
    Clicked,
    ClickHandled,
    /// The compositor's answer about activation tokens: the channel to ask on,
    /// or a token that was asked for.
    Token(TokenUpdate),
    /// Fleck started, or stopped.
    FleckRunning(bool),
    /// The icon was right-clicked: fetch the notes, then open the menu.
    MenuRequested,
    /// The notes came back, so the menu has something to list.
    MenuNotes(Vec<(String, String, bool)>),
    /// A menu item that doesn't name a note.
    Menu(MenuAction),
    /// A note picked from the menu, by uuid.
    MenuNote(String),
    /// The menu's window was closed - by picking an item, or by clicking away.
    PopupClosed(cosmic::iced::window::Id),
}

impl FleckApplet {
    /// Opens the right-click menu as a popup off the applet's own window.
    fn open_menu(&mut self) -> Task<Message> {
        if self.popup.is_some() {
            return self.close_menu();
        }
        cosmic::task::message(cosmic::Action::Surface(
            cosmic::surface::action::app_popup::<FleckApplet>(
                |_: &FleckApplet| cosmic::surface::action::LiveSettings::default(),
                move |state: &mut FleckApplet| {
                    let id = cosmic::iced::window::Id::unique();
                    state.popup = Some(id);
                    // A size, not the applet's default: left to itself a panel
                    // popup takes a width that makes a short menu a banner.
                    state.core.applet.get_popup_settings(
                        state.core.main_window_id().unwrap_or(id),
                        id,
                        Some((POPUP_WIDTH, u32::from(MENU_HEIGHT))),
                        None,
                        None,
                    )
                },
                Some(Box::new(|state: &FleckApplet| {
                    Element::from(state.core.applet.popup_container(state.menu()))
                        .map(cosmic::Action::App)
                })),
            ),
        ))
    }

    /// Closes the menu, if it is open. Every item closes it on the way out.
    fn close_menu(&mut self) -> Task<Message> {
        match self.popup.take() {
            Some(id) => cosmic::task::message(cosmic::Action::Surface(
                cosmic::surface::action::destroy_popup(id),
            )),
            None => Task::none(),
        }
    }

    /// What the right-click menu holds: a new note, showing or hiding every
    /// note at once, each note by name, and Quit.
    fn menu(&self) -> Element<'_, Message> {
        // One line per item, cut with an ellipsis: a note's name is its first
        // line of text, which can be a whole sentence, and a wrapped name
        // spilled out of the highlight behind it.
        let item = |label: String, message: Message| {
            cosmic::widget::button::custom(
                cosmic::widget::text::body(label)
                    .width(cosmic::iced::Length::Fill)
                    .ellipsize(cosmic::iced::advanced::text::Ellipsize::End(
                        cosmic::iced::advanced::text::EllipsizeHeightLimit::Lines(1),
                    )),
            )
            .width(cosmic::iced::Length::Fill)
            .padding([MENU_ITEM_PADDING_Y, MENU_ITEM_PADDING_X])
            // The note menu's item style: a rounded highlight, rather than the
            // square-cornered one `Button::MenuItem` paints by itself.
            .class(crate::app::style::menu_item_button_class())
            .on_press(message)
        };

        let mut menu = cosmic::widget::Column::with_capacity(6 + self.notes.len())
            // Fleck's window is a left-click away, but the menu offers it too:
            // the one place that lists everything the applet can do.
            .push(item(crate::fl!("applet-open"), Message::Clicked))
            .push(cosmic::widget::divider::horizontal::default())
            .push(item(
                crate::fl!("add-note"),
                Message::Menu(MenuAction::NewNote),
            ))
            .push(item(
                if self.anything_visible {
                    crate::fl!("applet-hide-notes")
                } else {
                    crate::fl!("applet-show-notes")
                },
                Message::Menu(MenuAction::ToggleAll),
            ));

        if !self.notes.is_empty() {
            menu = menu.push(cosmic::widget::divider::horizontal::default());
            for (uuid, name, _) in &self.notes {
                menu = menu.push(item(name.clone(), Message::MenuNote(uuid.clone())));
            }
        }

        let menu = menu
            .push(cosmic::widget::divider::horizontal::default())
            .push(item(
                crate::fl!("applet-quit"),
                Message::Menu(MenuAction::Quit),
            ));
        // A fixed width, not the popup's: the surface size is a suggestion the
        // content can argue with, and a long note name argued it wide.
        // The popup is the width every applet's popup is; the menu fills it,
        // with a little room so the rounded highlight never touches an edge.
        cosmic::widget::container(menu)
            .padding(MENU_PADDING)
            .width(cosmic::iced::Length::Fill)
            .into()
    }
}

impl cosmic::Application for FleckApplet {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Message>) {
        (
            Self {
                core,
                popup: None,
                notes: Vec::new(),
                anything_visible: false,
                running: false,
                tokens: None,
            },
            Task::none(),
        )
    }

    fn on_close_requested(&self, id: cosmic::iced::window::Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Run over the applet's own executor (cosmic::executor::Default,
            // the same tokio-backed one the app uses - zbus's `tokio`
            // feature needs a tokio reactor present) so a wedged Fleck blocks
            // only this task, never the UI thread.
            // Ask for a token first and act on the answer: a click that goes
            // straight to D-Bus cannot raise a window that is already open.
            Message::Clicked => {
                let close = self.close_menu();
                if let Some(tokens) = self.tokens.as_ref() {
                    let _ = tokens.send(TokenRequest {
                        app_id: APP_ID.to_string(),
                        exec: String::new(),
                    });
                    close
                } else {
                    // No compositor to ask (or it has not answered yet): the
                    // click still works, it just cannot raise anything.
                    Task::batch([
                        close,
                        Task::perform(handle_click(String::new()), |()| {
                            cosmic::Action::App(Message::ClickHandled)
                        }),
                    ])
                }
            }
            Message::FleckRunning(running) => {
                self.running = running;
                // Nothing to show a menu for once Fleck has gone.
                if running {
                    Task::none()
                } else {
                    self.close_menu()
                }
            }
            Message::Token(update) => match update {
                TokenUpdate::Init(tokens) => {
                    self.tokens = Some(tokens);
                    Task::none()
                }
                TokenUpdate::Finished => {
                    self.tokens = None;
                    Task::none()
                }
                TokenUpdate::ActivationToken { token, .. } => {
                    Task::perform(handle_click(token.unwrap_or_default()), |()| {
                        cosmic::Action::App(Message::ClickHandled)
                    })
                }
            },
            Message::ClickHandled => Task::none(),
            // The notes are fetched before the menu opens rather than while it
            // is up: a menu that appears and then rearranges itself under the
            // pointer is worse than one that appears a moment later.
            Message::MenuRequested => Task::perform(list_notes(), |notes| {
                cosmic::Action::App(Message::MenuNotes(notes))
            }),
            Message::MenuNotes(notes) => {
                self.anything_visible = notes.iter().any(|(_, _, visible)| *visible);
                self.notes = notes;
                self.open_menu()
            }
            Message::Menu(action) => {
                let close = self.close_menu();
                Task::batch([
                    close,
                    Task::perform(handle_menu(action, None), |()| {
                        cosmic::Action::App(Message::ClickHandled)
                    }),
                ])
            }
            Message::MenuNote(uuid) => {
                let close = self.close_menu();
                Task::batch([
                    close,
                    Task::perform(handle_show_note(uuid), |()| {
                        cosmic::Action::App(Message::ClickHandled)
                    }),
                ])
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        // An indicator, not a launcher: no Fleck, no icon. Fleck is started
        // from the app library, and the panel says whether it is up.
        if !self.running {
            return cosmic::widget::Space::new().into();
        }
        let button = self
            .core
            .applet
            .icon_button_from_handle(icons::mark())
            .on_press(Message::Clicked);
        // Left-click goes straight to Fleck's window - the thing the icon is
        // for - and right-click opens the menu of everything else.
        //
        // On release, not on press: a menu opened while the button is still
        // down catches the release that follows, which lands on whatever item
        // the pointer happens to be over - the first one - so a right-click
        // flickered and then opened Fleck.
        cosmic::widget::mouse_area(button)
            .on_right_release(Message::MenuRequested)
            .into()
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Message> {
        cosmic::iced::Subscription::batch([
            activation_token_subscription(0).map(Message::Token),
            watch_fleck().map(Message::FleckRunning),
        ])
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

/// Entry point for `fleck --applet`, called from `main()` before anything
/// else runs.
pub fn run() -> cosmic::iced::Result {
    cosmic::applet::run::<FleckApplet>(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_unknown_means_not_running() {
        assert!(is_not_running(&zbus::fdo::Error::ServiceUnknown(
            "io.github.joelebukatobi.Fleck".to_string()
        )));
    }

    #[test]
    fn name_has_no_owner_means_not_running() {
        assert!(is_not_running(&zbus::fdo::Error::NameHasNoOwner(
            "io.github.joelebukatobi.Fleck".to_string()
        )));
    }

    #[test]
    fn other_dbus_errors_are_not_treated_as_not_running() {
        assert!(!is_not_running(&zbus::fdo::Error::Failed(
            "fleck: broken".to_string()
        )));
        assert!(!is_not_running(&zbus::fdo::Error::AccessDenied(
            "nope".to_string()
        )));
        assert!(!is_not_running(&zbus::fdo::Error::Timeout(
            "slow".to_string()
        )));
    }

    /// Was `sibling_path_is_computed_from_applets_own_directory` /
    /// `sibling_path_falls_back_to_bare_name_with_no_parent` when the applet
    /// spawned a sibling `fleck` binary next to itself. Now it spawns its
    /// own executable, so the thing worth asserting is that the spawn
    /// target is `current_exe()` with no arguments (in particular, no
    /// `--applet`, which would re-enter the applet instead of starting the
    /// app).
    #[test]
    fn spawn_target_is_current_exe_with_no_applet_flag() {
        let command = app_command().expect("current_exe should resolve in tests");
        assert_eq!(
            command.get_program(),
            std::env::current_exe().expect("current_exe").as_os_str()
        );
        assert_eq!(
            command.get_args().count(),
            0,
            "must not pass --applet or any other flag"
        );
    }
}
