//! Where each block's runs landed, indexed once instead of searched per block.
//!
//! The furniture asks "where are this block's words" and "where is this row's cells" for every
//! block on the page. Answering by scanning the whole drawn page each time made that quadratic:
//! 593 blocks against 7 808 runs is 4.6 million comparisons, and it cost seven of the twelve
//! milliseconds a frame of this document took. One pass over the runs answers all of it.

use super::flow::Drawn;

/// Every block's rectangles, by block index.
pub(crate) struct Runs<'a> {
    /// The union of a block's run rectangles: where the block's words are.
    area: Vec<Option<egui::Rect>>,
    /// The first run of a block that drew no text — a fence's or a quote's marker run.
    anchor: Vec<Option<&'a Drawn>>,
    /// The union of a block's table-cell boxes: the cell, not the glyphs inside it.
    cell: Vec<Option<egui::Rect>>,
}

impl<'a> Runs<'a> {
    /// Index `drawn` by the block each run belongs to, in one pass and in drawing order.
    pub(crate) fn of(drawn: &'a [Drawn], blocks: usize) -> Self {
        let mut runs =
            Self { area: vec![None; blocks], anchor: vec![None; blocks], cell: vec![None; blocks] };
        for run in drawn {
            if let Some(slot) = runs.area.get_mut(run.block) {
                *slot = Some(slot.map_or(run.rect, |area| area.union(run.rect)));
                if run.galley.is_none()
                    && let Some(anchor) = runs.anchor.get_mut(run.block)
                {
                    anchor.get_or_insert(run);
                }
                if let Some(cell) = run.cell
                    && let Some(slot) = runs.cell.get_mut(run.block)
                {
                    *slot = Some(slot.map_or(cell, |area| area.union(cell)));
                }
            }
        }
        runs
    }

    /// The words of one block.
    pub(crate) fn area(&self, block: usize) -> Option<egui::Rect> {
        self.area.get(block).copied().flatten()
    }

    /// The run of one block that drew no text, if it had one.
    pub(crate) fn anchor(&self, block: usize) -> Option<&'a Drawn> {
        self.anchor.get(block).copied().flatten()
    }

    /// One block's cell box, for a table's bands and rules.
    pub(crate) fn cell(&self, block: usize) -> Option<egui::Rect> {
        self.cell.get(block).copied().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::super::flow::Drawn;

    fn run(block: usize, top: f32, height: f32) -> Drawn {
        Drawn {
            run: super::super::map::Run {
                text: String::new(),
                source: 0..0,
                style: super::super::map::Style::Plain,
                url: None,
                picture: None,
            },
            rect: egui::Rect::from_min_size(egui::pos2(10.0, top), egui::vec2(30.0, height)),
            block,
            galley: None,
            cell: None,
        }
    }

    #[test]
    fn every_run_lands_in_its_own_block() {
        let drawn = vec![run(0, 0.0, 10.0), run(1, 10.0, 10.0), run(0, 20.0, 10.0)];
        let runs = super::Runs::of(&drawn, 2);
        let first = runs.area(0).expect("block 0 was drawn");
        assert_eq!((first.top(), first.bottom()), (0.0, 30.0), "the runs of a block are one area");
        assert_eq!(runs.area(1).map(|area| area.top()), Some(10.0));
        assert_eq!(runs.area(2), None, "a block nobody drew has no area");
    }

    #[test]
    fn the_anchor_is_the_first_run_without_a_galley() {
        let ctx = egui::Context::default();
        let mut drawn = vec![run(0, 0.0, 10.0), run(0, 10.0, 10.0)];
        crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
            drawn[1].galley = Some(ui.ctx().fonts_mut(|fonts| {
                fonts.layout_no_wrap(
                    "a".to_owned(),
                    egui::FontId::proportional(10.0),
                    egui::Color32::WHITE,
                )
            }));
        });
        let runs = super::Runs::of(&drawn, 1);
        assert_eq!(runs.anchor(0).map(|run| run.rect.top()), Some(0.0), "the mark, not the word");
    }
}
