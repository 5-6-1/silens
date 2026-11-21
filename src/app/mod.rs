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
pub(crate) mod helix;
pub(crate) use self::helix::*;
pub(crate) mod ui;
pub(crate) use self::ui::*;
pub(crate) mod view;
pub(crate) use self::view::*;

pub(crate) use quick::QuickOpen;
