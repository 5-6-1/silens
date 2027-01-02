//! The application object, split into groups so the shape of the code is the shape of the job.
//!
//! Each group directory declares its own modules and re-exports its parent, so a file inside one
//! keeps the short paths it was written with; the group itself is re-exported here, so the rest of
//! the crate keeps saying `crate::app::frame` no matter which directory a file sits in.

pub(crate) mod control;
pub(crate) use self::control::*;
pub(crate) mod edit;
pub(crate) use self::edit::*;
pub(crate) mod find;
pub(crate) use self::find::*;
// The Helix key table is the plain text configuration's, so it lives under `configure/plain/keys`.
// It is re-exported here so the rest of the crate keeps saying `crate::app::helix_state`; nothing
// in `app/` reaches into `configure/` for it.
pub(crate) use crate::configure::plain::keys::helix;
pub(crate) use crate::configure::plain::keys::*;
pub(crate) mod ui;
pub(crate) use self::ui::*;
pub(crate) mod shell_port;
pub(crate) mod startup_open;
pub(crate) mod view;
pub(crate) use self::view::*;

pub(crate) use quick::QuickOpen;
