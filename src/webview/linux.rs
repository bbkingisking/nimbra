//! The email's web view on Linux: WPE WebKit, drawn by the app itself (`wpe/`). Without it
//! (WPE did not load, or its sandbox can't run: `wpe::chosen`) no view is made, and emails
//! show in Nimbra's own reader.

pub use super::wpe::WpeView as HtmlView;

/// What `snapshot` answers in. WPE's view takes none (it is drawn in the app's frame), but
/// the app reads any in this one.
pub const SNAPSHOT_FORMAT: image::ImageFormat = image::ImageFormat::Png;

/// Never ahead: the view is drawn in the app's own frame.
pub const MOVES_AHEAD_WHILE_SCROLLING: bool = false;

/// The tallest email (points) a picture is taken of (`MailViews::take_snapshots`): short
/// ones only, for memory; they only stand in while a message opens or folds.
pub const TALLEST_PICTURE: f32 = 1500.;
