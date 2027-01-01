//! The windows that belong to an event: which apps stood beside each other, and how wide.
//!
//! The window manager tells also the title of each window, which can hold the name of a letter or of a person. It is
//! never taken out of its answer.

use crate::json::Json;

/// So many windows are put beside each other at once.
pub const MOST: usize = 32;
/// The widths of the desktop, in tenths of a percent of the screen.
const WIDTHS: [u16; 4] = [250, 500, 618, WHOLE];
/// A window is a little narrower than its share, for the gaps around it.
const NEAR: u16 = 40;
/// A narrower share cannot be asked for.
pub(crate) const LEAST: u16 = 50;
/// The whole screen.
pub(crate) const WHOLE: u16 = 1_000;

/// An app that stands on the desk of an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    /// The name by which the desktop knows it, such as `org.beonux.Terminal`.
    pub app: String,
    /// Its share of the screen, in tenths of a percent.
    pub width: u16,
}

/// A window that is open now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    /// Its number.
    pub id: u64,
    /// The app.
    pub app: String,
    /// The desktop on which it stands. None while it waits in the dock.
    pub desktop: Option<u64>,
    /// Its column and its row. None while it floats.
    pub place: Option<(u64, u64)>,
    /// How wide it is, in points.
    pub width: u64,
}

/// What the window manager answered to `"Windows"`. A window without a number or an app is left out.
#[must_use]
pub fn windows(answer: &str) -> Vec<Open> {
    let all = Json::read(answer);
    let all = all
        .as_ref()
        .and_then(|all| all.get("Ok"))
        .and_then(|all| all.get("Windows"));
    all.map_or(&[][..], Json::list).iter().filter_map(window).collect()
}

fn window(about: &Json) -> Option<Open> {
    let (id, app) = (
        about.get("id").and_then(Json::id),
        about.get("app_id").and_then(Json::text),
    );
    let layout = about.get("layout");
    let pair = |name| layout.and_then(|layout| layout.get(name)).and_then(pair);
    id.zip(app).map(|(id, app)| Open {
        id,
        app: app.to_owned(),
        desktop: about.get("workspace_id").and_then(Json::id),
        place: pair("pos_in_scrolling_layout"),
        width: pair("window_size").map_or(0, |(width, _)| width),
    })
}

/// Two whole numbers.
fn pair(about: &Json) -> Option<(u64, u64)> {
    match about.list() {
        [first, second] => first.id().zip(second.id()),
        _ => None,
    }
}

/// How wide the screen in use is, from the answer to `"FocusedOutput"`.
#[must_use]
pub fn screen(answer: &str) -> Option<u64> {
    let all = Json::read(answer);
    let path = ["Ok", "FocusedOutput", "logical", "width"];
    let width = path.iter().try_fold(all.as_ref()?, |inside, name| inside.get(name));
    width.and_then(Json::id).filter(|width| *width > 0)
}

/// Whether the window manager did what it was asked.
#[must_use]
pub fn is_done(answer: &str) -> bool {
    Json::read(answer).is_some_and(|all| all.get("Ok").is_some())
}

/// The windows that stand beside the app `me`, from left to right. What floats or waits in the dock is left out.
#[must_use]
pub fn desk(open: &[Open], me: &str, screen: u64) -> Vec<Spot> {
    let here = open.iter().find(|window| window.app == me);
    let here = here.and_then(|window| window.desktop);
    let Some(here) = here else { return Vec::new() };
    let beside = |window: &&Open| window.app != me && window.place.is_some() && window.desktop == Some(here);
    let mut found: Vec<_> = open.iter().filter(beside).collect();
    found.sort_by_key(|window| window.place);
    found.truncate(MOST);
    let spot = |window: &Open| Spot {
        app: window.app.clone(),
        width: share(window.width, screen),
    };
    found.into_iter().map(spot).collect()
}

/// The share of the screen that a window of this width has: one of the widths of the desktop when it is near one.
fn share(width: u64, screen: u64) -> u16 {
    let share = (width * 1_000 / screen.max(1)).clamp(LEAST.into(), WHOLE.into()) as u16;
    let near = WIDTHS.into_iter().find(|known| known.abs_diff(share) <= NEAR);
    near.unwrap_or(share)
}

/// A number for each app of the desk that is open, and the apps that have to be started. Two windows of one app are two
/// windows here.
#[must_use]
pub fn found(desk: &[Spot], open: &[Open]) -> (Vec<(u64, u16)>, Vec<String>) {
    let mut free: Vec<&Open> = open.iter().collect();
    let (mut here, mut missing) = (Vec::new(), Vec::new());
    for spot in desk {
        match free.iter().position(|window| window.app == spot.app) {
            Some(at) => here.push((free.remove(at).id, spot.width)),
            None => missing.push(spot.app.clone()),
        }
    }
    (here, missing)
}

/// What is asked so that these windows stand beside each other on a desktop of their own.
#[must_use]
pub fn place(windows: &[(u64, u16)]) -> String {
    let one = |(id, width): &(u64, u16)| format!(r#"{{"id":{id},"width":{}.{}}}"#, width / 10, width % 10);
    let all: Vec<_> = windows.iter().map(one).collect();
    format!(r#"{{"Action":{{"PlaceWindows":{{"windows":[{}]}}}}}}"#, all.join(","))
}
