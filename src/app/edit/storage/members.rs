//! Walking into a container: what a click or Space on a member does.
//!
//! A folder member is a file of its own and opens the way any file does. An archive member lives
//! inside the zip (`Source::Indirect`): it is read through its parent and can never be written
//! back, which is why its tab is 只读 and `save` refuses it.

use crate::i18n::{self, Val};
use crate::*;

impl App {
    pub(crate) fn open_selected(&mut self) {
        let (source, member) = {
            let Some(doc) = self.tabs.get(self.active) else {
                return;
            };
            let Data::Container(container) = doc.data() else {
                return;
            };
            let Some(member) = container.members.get(self.state[self.active].view.cursor) else {
                return;
            };
            (doc.source().clone(), member.clone())
        };
        match source {
            // A folder's member is a file of its own, so it opens the way any file does.
            Source::Direct(dir) if dir.is_dir() => self.open(dir.join(&member.name)),
            // An archive's member lives inside it: read through the parent, never written back.
            parent => self.open_member(parent, &member),
        }
    }

    /// Show a member of an archive in a tab of its own.
    ///
    /// The tab's source is `Source::Indirect(parent, name)`, so `Source::read_range` reads the
    /// member out of the zip and `active_text` refuses to hand a path to `save` — a member is
    /// inside something the reader never opened, and writing it would mean rewriting the whole
    /// archive. A member that is itself an archive opens as one; that is one line, because
    /// `Source::members` walks the parent chain already.
    pub(crate) fn open_member(&mut self, parent: Source, member: &Member) {
        if member.is_dir {
            return;
        }
        let source = Source::Indirect(Box::new(parent.clone()), member.name.clone());
        let display = source.display();
        if let Some(index) = self.tabs.iter().position(|doc| doc.source().display() == display) {
            self.leave_settings();
            self.focus_tab(index);
            self.render = None;
            return;
        }
        // `Document::from_member` takes the *parent*, not the finished member source: handing it
        // `source` wrapped the member twice (`zip!/data.csv!/data.csv`) and every read then tried
        // to open a 12-byte CSV as an archive.
        let mut doc = Document::from_member(parent, member.name.clone(), member.size);
        let head = doc.source().read_range(0, 4096).unwrap_or_default();
        let binary = matches!(doc.kind(), Kind::Binary) || crate::encoding::decode(&head).binary;
        let loaded = if doc.kind() == Kind::Container {
            doc.load_container()
        } else if binary {
            // Nothing to decode: the notice needs the name and the size, both already known.
            Ok(())
        } else {
            doc.load_text_window(0, crate::app::ui::files_window::first_window_bytes())
        };
        if let Err(error) = loaded {
            let message = i18n::tf("member-unreadable", &[("error", Val::Str(error.to_string()))]);
            self.notice_info(message.clone());
            self.notice_error(message);
            return;
        }
        let name = doc.name().to_owned();
        self.leave_settings();
        self.tabs.push(doc);
        self.state.push(TabState::default());
        self.focus_tab(self.tabs.len() - 1);
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.binary = Some(binary);
            state.file.read_only_by_choice = true;
        }
        // Members are text like any other when they are text; a binary member keeps the notice.
        if !binary {
            let index = crate::configure::READ_ONLY_CONFIG;
            self.switch_config(index);
        }
        self.render = None;
        self.notice_info(name);
    }
}
