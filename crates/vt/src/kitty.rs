use libghostty_vt::kitty::graphics::{self, PlacementIterator};
use libghostty_vt::style::StyleColor;
use libghostty_vt::terminal::{Point as VtPoint, PointCoordinate};

use crate::term::{Error, Terminal};

const PLACEHOLDER: char = '\u{10EEEE}';
const PLACEHOLDER_ID_BASE: u32 = 0x4000_0000;

const DIACRITICS: [u32; 297] = [
    0x0305, 0x030D, 0x030E, 0x0310, 0x0312, 0x033D, 0x033E, 0x033F, 0x0346, 0x034A, 0x034B, 0x034C,
    0x0350, 0x0351, 0x0352, 0x0357, 0x035B, 0x0363, 0x0364, 0x0365, 0x0366, 0x0367, 0x0368, 0x0369,
    0x036A, 0x036B, 0x036C, 0x036D, 0x036E, 0x036F, 0x0483, 0x0484, 0x0485, 0x0486, 0x0487, 0x0592,
    0x0593, 0x0594, 0x0595, 0x0597, 0x0598, 0x0599, 0x059C, 0x059D, 0x059E, 0x059F, 0x05A0, 0x05A1,
    0x05A8, 0x05A9, 0x05AB, 0x05AC, 0x05AF, 0x05C4, 0x0610, 0x0611, 0x0612, 0x0613, 0x0614, 0x0615,
    0x0616, 0x0617, 0x0657, 0x0658, 0x0659, 0x065A, 0x065B, 0x065D, 0x065E, 0x06D6, 0x06D7, 0x06D8,
    0x06D9, 0x06DA, 0x06DB, 0x06DC, 0x06DF, 0x06E0, 0x06E1, 0x06E2, 0x06E4, 0x06E7, 0x06E8, 0x06EB,
    0x06EC, 0x0730, 0x0732, 0x0733, 0x0735, 0x0736, 0x073A, 0x073D, 0x073F, 0x0740, 0x0741, 0x0743,
    0x0745, 0x0747, 0x0749, 0x074A, 0x07EB, 0x07EC, 0x07ED, 0x07EE, 0x07EF, 0x07F0, 0x07F1, 0x07F3,
    0x0816, 0x0817, 0x0818, 0x0819, 0x081B, 0x081C, 0x081D, 0x081E, 0x081F, 0x0820, 0x0821, 0x0822,
    0x0823, 0x0825, 0x0826, 0x0827, 0x0829, 0x082A, 0x082B, 0x082C, 0x082D, 0x0951, 0x0953, 0x0954,
    0x0F82, 0x0F83, 0x0F86, 0x0F87, 0x135D, 0x135E, 0x135F, 0x17DD, 0x193A, 0x1A17, 0x1A75, 0x1A76,
    0x1A77, 0x1A78, 0x1A79, 0x1A7A, 0x1A7B, 0x1A7C, 0x1B6B, 0x1B6D, 0x1B6E, 0x1B6F, 0x1B70, 0x1B71,
    0x1B72, 0x1B73, 0x1CD0, 0x1CD1, 0x1CD2, 0x1CDA, 0x1CDB, 0x1CE0, 0x1DC0, 0x1DC1, 0x1DC3, 0x1DC4,
    0x1DC5, 0x1DC6, 0x1DC7, 0x1DC8, 0x1DC9, 0x1DCB, 0x1DCC, 0x1DD1, 0x1DD2, 0x1DD3, 0x1DD4, 0x1DD5,
    0x1DD6, 0x1DD7, 0x1DD8, 0x1DD9, 0x1DDA, 0x1DDB, 0x1DDC, 0x1DDD, 0x1DDE, 0x1DDF, 0x1DE0, 0x1DE1,
    0x1DE2, 0x1DE3, 0x1DE4, 0x1DE5, 0x1DE6, 0x1DFE, 0x20D0, 0x20D1, 0x20D4, 0x20D5, 0x20D6, 0x20D7,
    0x20DB, 0x20DC, 0x20E1, 0x20E7, 0x20E9, 0x20F0, 0x2CEF, 0x2CF0, 0x2CF1, 0x2DE0, 0x2DE1, 0x2DE2,
    0x2DE3, 0x2DE4, 0x2DE5, 0x2DE6, 0x2DE7, 0x2DE8, 0x2DE9, 0x2DEA, 0x2DEB, 0x2DEC, 0x2DED, 0x2DEE,
    0x2DEF, 0x2DF0, 0x2DF1, 0x2DF2, 0x2DF3, 0x2DF4, 0x2DF5, 0x2DF6, 0x2DF7, 0x2DF8, 0x2DF9, 0x2DFA,
    0x2DFB, 0x2DFC, 0x2DFD, 0x2DFE, 0x2DFF, 0xA66F, 0xA67C, 0xA67D, 0xA6F0, 0xA6F1, 0xA8E0, 0xA8E1,
    0xA8E2, 0xA8E3, 0xA8E4, 0xA8E5, 0xA8E6, 0xA8E7, 0xA8E8, 0xA8E9, 0xA8EA, 0xA8EB, 0xA8EC, 0xA8ED,
    0xA8EE, 0xA8EF, 0xA8F0, 0xA8F1, 0xAAB0, 0xAAB2, 0xAAB3, 0xAAB7, 0xAAB8, 0xAABE, 0xAABF, 0xAAC1,
    0xFE20, 0xFE21, 0xFE22, 0xFE23, 0xFE24, 0xFE25, 0xFE26, 0x10A0F, 0x10A38, 0x1D185, 0x1D186,
    0x1D187, 0x1D188, 0x1D189, 0x1D1AA, 0x1D1AB, 0x1D1AC, 0x1D1AD, 0x1D242, 0x1D243, 0x1D244,
];

fn diacritic(mark: char) -> Option<u32> {
    let index = DIACRITICS.binary_search(&u32::from(mark)).ok()?;
    u32::try_from(index).ok()
}

fn color_id(color: StyleColor) -> u32 {
    match color {
        StyleColor::None => 0,
        StyleColor::Palette(index) => u32::from(index.0),
        StyleColor::Rgb(rgb) => {
            (u32::from(rgb.r) << 16) | (u32::from(rgb.g) << 8) | u32::from(rgb.b)
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Slot {
    low: u32,
    placement: u32,
    row: Option<u32>,
    col: Option<u32>,
    high: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
struct Run {
    slot: Slot,
    x: u16,
    y: u16,
    len: u32,
    rows: u32,
}

impl Run {
    fn image(&self) -> u32 {
        self.slot.low | (self.slot.high.unwrap_or(0) << 24)
    }

    fn col(&self) -> u32 {
        self.slot.col.unwrap_or(0)
    }

    fn row(&self) -> u32 {
        self.slot.row.unwrap_or(0)
    }

    fn takes(&self, next: &Slot) -> bool {
        self.slot.low == next.low
            && self.slot.placement == next.placement
            && next.row.is_none_or(|row| Some(row) == self.slot.row)
            && next.col.is_none_or(|col| col == self.col() + self.len)
            && next.high.is_none_or(|high| Some(high) == self.slot.high)
    }

    fn stacks(&self, below: &Run) -> bool {
        self.image() == below.image()
            && self.slot.placement == below.slot.placement
            && self.x == below.x
            && self.len == below.len
            && self.col() == below.col()
            && u32::from(self.y) + self.rows == u32::from(below.y)
            && self.row() + self.rows == below.row()
    }
}

#[derive(Debug, Clone, Copy)]
struct Virtual {
    image: u32,
    placement: u32,
    cols: u32,
    rows: u32,
    z: i32,
}

fn covered(first: u32, span: u32, cell: f64, offset: f64, extent: f64) -> Option<(u32, u32)> {
    let from = ((offset / cell) - 0.5).ceil().max(0.0);
    let to = (((offset + extent) / cell) + 0.5).floor().max(0.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "both are whole and not below zero"
    )]
    let (from, to) = (from as u32, to as u32);
    let (from, to) = (first.max(from), (first + span).min(to));
    (from < to).then_some((from, to))
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "both are whole and within the image"
)]
fn source(from: u32, to: u32, cell: f64, offset: f64, scale: f64, size: u32) -> (u32, u32) {
    let limit = f64::from(size);
    let start = ((f64::from(from) * cell - offset) / scale)
        .clamp(0.0, limit)
        .floor();
    let end = ((f64::from(to) * cell - offset) / scale)
        .clamp(0.0, limit)
        .ceil();
    (start as u32, ((end - start) as u32).max(1))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Rgb,
    Rgba,
    Gray,
    GrayAlpha,
    Png,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub id: u32,
    pub number: u32,
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub generation: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub image: u32,
    pub placement: u32,
    pub image_generation: u64,
    pub z: i32,
    pub col: i32,
    pub row: i32,
    pub cols: u32,
    pub rows: u32,
    pub width: u32,
    pub height: u32,
    pub x_offset: u32,
    pub y_offset: u32,
    pub source_x: u32,
    pub source_y: u32,
    pub source_width: u32,
    pub source_height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Graphics {
    pub generation: u64,
    pub placements: Vec<Placement>,
}

pub(crate) struct Images {
    iter: PlacementIterator<'static>,
}

impl Images {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self {
            iter: PlacementIterator::new()?,
        })
    }
}

impl Terminal {
    pub fn graphics(&self) -> Graphics {
        let vt = self.vt();
        let Ok(storage) = vt.kitty_graphics() else {
            return Graphics::default();
        };
        let generation = storage.generation().unwrap_or(0);
        if generation == 0 {
            return Graphics::default();
        }
        let mut images = self.images().borrow_mut();
        let Ok(mut iteration) = images.iter.update(&storage) else {
            return Graphics::default();
        };
        let mut placements = Vec::new();
        let mut virtuals = Vec::new();
        while let Some(current) = iteration.next() {
            let Ok(id) = current.image_id() else {
                continue;
            };
            match current.is_virtual() {
                Ok(false) => {}
                Ok(true) => {
                    virtuals.push(Virtual {
                        image: id,
                        placement: current.placement_id().unwrap_or(0),
                        cols: current.columns().unwrap_or(0),
                        rows: current.rows().unwrap_or(0),
                        z: current.z().unwrap_or(0),
                    });
                    continue;
                }
                Err(_) => continue,
            }
            let Some(image) = storage.image(id) else {
                continue;
            };
            let Ok(info) = current.placement_render_info(&image, vt) else {
                continue;
            };
            if !info.viewport_visible {
                continue;
            }
            placements.push(Placement {
                image: id,
                placement: current.placement_id().unwrap_or(0),
                image_generation: image.generation().unwrap_or(0),
                z: current.z().unwrap_or(0),
                col: info.viewport_col,
                row: info.viewport_row,
                cols: info.grid_cols,
                rows: info.grid_rows,
                width: info.pixel_width,
                height: info.pixel_height,
                x_offset: current.x_offset().unwrap_or(0),
                y_offset: current.y_offset().unwrap_or(0),
                source_x: info.source_x,
                source_y: info.source_y,
                source_width: info.source_width,
                source_height: info.source_height,
            });
        }
        if !virtuals.is_empty() {
            self.placeholder_placements(&storage, &virtuals, &mut placements);
        }
        placements.sort_by_key(|placement| (placement.z, placement.image, placement.placement));
        Graphics {
            generation,
            placements,
        }
    }

    fn slot(&self, x: u16, y: u16) -> Option<Slot> {
        let at = VtPoint::Viewport(PointCoordinate { x, y: u32::from(y) });
        let grid_ref = self.vt().grid_ref(at).ok()?;
        let mut chars = ['\0'; 8];
        let len = grid_ref.graphemes(&mut chars).ok()?;
        if len == 0 || chars[0] != PLACEHOLDER {
            return None;
        }
        let style = grid_ref.style().ok()?;
        let mark = |index: usize| chars[..len].get(index).copied().and_then(diacritic);
        Some(Slot {
            low: color_id(style.fg_color),
            placement: color_id(style.underline_color),
            row: mark(1),
            col: mark(2),
            high: mark(3).filter(|high| *high <= 0xff),
        })
    }

    fn placeholder_runs(&self) -> Vec<Run> {
        let (cols, rows) = self.size();
        let mut runs: Vec<Run> = Vec::new();
        for y in 0..rows {
            let mut open: Option<Run> = None;
            let close = |run: Option<Run>, runs: &mut Vec<Run>| {
                let Some(run) = run else {
                    return;
                };
                match runs.iter_mut().find(|above| above.stacks(&run)) {
                    Some(above) => above.rows += 1,
                    None => runs.push(run),
                }
            };
            for x in 0..cols {
                let slot = self.slot(x, y);
                match (open.as_mut(), slot) {
                    (Some(run), Some(next)) if run.takes(&next) => run.len += 1,
                    (_, next) => {
                        close(open.take(), &mut runs);
                        open = next.map(|slot| Run {
                            slot,
                            x,
                            y,
                            len: 1,
                            rows: 1,
                        });
                    }
                }
            }
            close(open.take(), &mut runs);
        }
        runs
    }

    fn placeholder_placements(
        &self,
        storage: &graphics::Graphics<'_>,
        virtuals: &[Virtual],
        placements: &mut Vec<Placement>,
    ) {
        let (cell_w, cell_h) = match self.cell_px() {
            (0, _) | (_, 0) => (1, 2),
            cell => cell,
        };
        let total_cols = u32::from(self.size().0);
        for run in self.placeholder_runs() {
            let id = run.image();
            let Some(placed) = virtuals.iter().find(|v| {
                v.image == id && (run.slot.placement == 0 || v.placement == run.slot.placement)
            }) else {
                continue;
            };
            let Some(image) = storage.image(id) else {
                continue;
            };
            let (Ok(width), Ok(height)) = (image.width(), image.height()) else {
                continue;
            };
            if width == 0 || height == 0 {
                continue;
            }
            let grid_cols = if placed.cols == 0 {
                width.div_ceil(cell_w)
            } else {
                placed.cols
            };
            let grid_rows = if placed.rows == 0 {
                height.div_ceil(cell_h)
            } else {
                placed.rows
            };
            let (cw, ch) = (f64::from(cell_w), f64::from(cell_h));
            let (box_w, box_h) = (f64::from(grid_cols) * cw, f64::from(grid_rows) * ch);
            let (img_w, img_h) = (f64::from(width), f64::from(height));
            let scale = if img_w * box_h > img_h * box_w {
                box_w / img_w
            } else {
                box_h / img_h
            };
            let (off_x, off_y) = ((box_w - img_w * scale) / 2.0, (box_h - img_h * scale) / 2.0);
            let Some((col_from, col_to)) = covered(run.col(), run.len, cw, off_x, img_w * scale)
            else {
                continue;
            };
            let Some((row_from, row_to)) = covered(run.row(), run.rows, ch, off_y, img_h * scale)
            else {
                continue;
            };
            let (source_x, source_width) = source(col_from, col_to, cw, off_x, scale, width);
            let (source_y, source_height) = source(row_from, row_to, ch, off_y, scale, height);
            let (cols, rows) = (col_to - col_from, row_to - row_from);
            let col = u32::from(run.x) + (col_from - run.col());
            let row = u32::from(run.y) + (row_from - run.row());
            placements.push(Placement {
                image: id,
                placement: PLACEHOLDER_ID_BASE | (row * total_cols + col),
                image_generation: image.generation().unwrap_or(0),
                z: placed.z,
                col: i32::try_from(col).unwrap_or(i32::MAX),
                row: i32::try_from(row).unwrap_or(i32::MAX),
                cols,
                rows,
                width: cols * cell_w,
                height: rows * cell_h,
                x_offset: 0,
                y_offset: 0,
                source_x,
                source_y,
                source_width,
                source_height,
            });
        }
    }

    pub fn image(&self, id: u32) -> Option<Image> {
        let storage = self.vt().kitty_graphics().ok()?;
        let image = storage.image(id)?;
        Some(Image {
            id,
            number: image.number().unwrap_or(0),
            width: image.width().ok()?,
            height: image.height().ok()?,
            format: match image.format().ok()? {
                graphics::ImageFormat::Rgb => ImageFormat::Rgb,
                graphics::ImageFormat::Rgba => ImageFormat::Rgba,
                graphics::ImageFormat::Gray => ImageFormat::Gray,
                graphics::ImageFormat::GrayAlpha => ImageFormat::GrayAlpha,
                graphics::ImageFormat::Png => ImageFormat::Png,
                _ => return None,
            },
            generation: image.generation().unwrap_or(0),
            data: image.data().ok()?.to_vec(),
        })
    }
}
