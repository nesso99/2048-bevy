//! Palette, type, and layout from docs/architecture.md. Bevy-free.

use crate::motion::cell_px;

pub const PAGE: &str = "#faf8ef";
pub const TEXT: &str = "#776e65";
pub const BOARD: &str = "#bbada0";
pub const BUTTON: &str = "#8f7a66";
pub const BUTTON_TEXT: &str = "#f9f6f2";
pub const WELL_LABEL: &str = "#eee4da";
pub const RULE: &str = "#d8d4d0";
pub const GLOW: (f32, f32, f32) = (243.0, 215.0, 116.0);
pub const BREAKPOINT: f32 = 520.0;
pub const OPEN_WIDTH: f32 = 640.0;
pub const OPEN_HEIGHT: f32 = 800.0;
pub const TITLE: &str = "2048";

pub const ORIGINAL: &str = "https://gabrielecirulli.github.io/2048/";
pub const CIRULLI: &str = "http://gabrielecirulli.com";
pub const VEEWO: &str = "https://itunes.apple.com/us/app/1024!/id823499224";
pub const THREES: &str = "http://asherv.com/threes/";

pub const CLEAR_SANS_REGULAR: &[u8] = include_bytes!("../assets/fonts/ClearSans-Regular.ttf");
pub const CLEAR_SANS_BOLD: &[u8] = include_bytes!("../assets/fonts/ClearSans-Bold.ttf");
#[cfg(test)]
pub const CLEAR_SANS_LICENSE: &str = include_str!("../assets/fonts/LICENSE");
pub const APPLE_TOUCH_ICON: &[u8] = include_bytes!("../assets/icon/apple-touch-icon.png");

/// Empty cell `rgba(238, 228, 218, 0.35)`.
pub const EMPTY: (f32, f32, f32, f32) = (238.0, 228.0, 218.0, 0.35);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub text: &'static str,
    pub bold: bool,
    pub url: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    HowTo,
    Rule,
    Note,
    Credit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub wide: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    /// `None` when the stylesheet sets no box-shadow (8–64 and 4096+).
    pub alpha: Option<f32>,
    pub inset: f32,
}

impl Layout {
    pub fn from_width(width: f32) -> Self {
        Self {
            wide: width > BREAKPOINT,
        }
    }

    pub fn column(self) -> f32 {
        if self.wide {
            500.0
        } else {
            280.0
        }
    }

    pub fn cell(self) -> f32 {
        if self.wide {
            106.25
        } else {
            57.5
        }
    }

    pub fn tile(self) -> f32 {
        if self.wide {
            107.0
        } else {
            58.0
        }
    }

    pub fn gap(self) -> f32 {
        if self.wide {
            15.0
        } else {
            10.0
        }
    }

    pub fn body(self) -> f32 {
        if self.wide {
            18.0
        } else {
            15.0
        }
    }

    pub fn title(self) -> f32 {
        if self.wide {
            80.0
        } else {
            27.0
        }
    }

    pub fn title_line(self) -> f32 {
        if self.wide {
            112.0
        } else {
            self.title()
        }
    }

    pub fn pad_x(self) -> f32 {
        if self.wide {
            0.0
        } else {
            20.0
        }
    }

    pub fn pad_y(self) -> f32 {
        if self.wide {
            80.0
        } else {
            20.0
        }
    }

    pub fn board_margin(self) -> f32 {
        if self.wide {
            40.0
        } else {
            17.0
        }
    }

    pub fn title_margin(self) -> f32 {
        if self.wide {
            0.0
        } else {
            15.0
        }
    }

    pub fn heading_gap(self) -> f32 {
        if self.wide {
            0.0
        } else {
            10.0
        }
    }

    pub fn score_margin(self) -> f32 {
        if self.wide {
            8.0
        } else {
            0.0
        }
    }

    pub fn score_pad_x(self) -> f32 {
        if self.wide {
            25.0
        } else {
            10.0
        }
    }

    pub fn intro_line(self) -> f32 {
        if self.wide {
            42.0
        } else {
            1.65
        }
    }

    pub fn overlay_font(self) -> f32 {
        if self.wide {
            60.0
        } else {
            30.0
        }
    }

    pub fn overlay_margin(self) -> f32 {
        if self.wide {
            222.0
        } else {
            90.0
        }
    }

    pub fn overlay_buttons(self) -> f32 {
        if self.wide {
            59.0
        } else {
            30.0
        }
    }

    /// Tile offset inside the board. Wide matches [`cell_px`]. Narrow is pad 10 plus `floor(67.5 × i)`.
    pub fn tile_pos(self, cell: f32) -> f32 {
        if self.wide {
            return cell_px(cell);
        }
        let i = cell.floor();
        let f = cell - i;
        let a = (67.5 * i).floor();
        let b = (67.5 * (i + 1.0)).floor();
        10.0 + a + (b - a) * f
    }

    pub fn tile_text(self, value: u32) -> f32 {
        let group = if value >= 4096 {
            3
        } else if value >= 1024 {
            2
        } else if value >= 128 {
            1
        } else {
            0
        };
        if self.wide {
            [55.0, 45.0, 35.0, 30.0][group]
        } else {
            [35.0, 25.0, 15.0, 10.0][group]
        }
    }

    /// Fixed wide chrome, before the wrapping lines add height. Already taller than a 900px window.
    #[cfg(test)]
    pub fn wide_floor(self) -> f32 {
        debug_assert!(self.wide);
        self.pad_y()
            + self.title_line()
            + 42.0
            + self.board_margin()
            + self.column()
            + 50.0
            + 20.0
            + 1.0
            + 30.0
            + 20.0
            + 1.0
            + 30.0
            + self.pad_y()
    }
}

pub fn tile_fill(value: u32) -> &'static str {
    match value {
        2 => "#eee4da",
        4 => "#ede0c8",
        8 => "#f2b179",
        16 => "#f59563",
        32 => "#f67c5f",
        64 => "#f65e3b",
        128 => "#edcf72",
        256 => "#edcc61",
        512 => "#edc850",
        1024 => "#edc53f",
        2048 => "#edc22e",
        _ => "#3c3a32",
    }
}

pub fn tile_ink(value: u32) -> &'static str {
    if value <= 4 {
        TEXT
    } else {
        "#f9f6f2"
    }
}

pub fn glow(value: u32) -> Glow {
    const LIT: [(u32, f32, f32); 5] = [
        (128, 0.2381, 0.14286),
        (256, 0.31746, 0.19048),
        (512, 0.39683, 0.23810),
        (1024, 0.47619, 0.28571),
        (2048, 0.55556, 0.33333),
    ];
    if let Some((_, alpha, inset)) = LIT.iter().find(|(tile, _, _)| *tile == value) {
        return Glow {
            alpha: Some(*alpha),
            inset: *inset,
        };
    }
    if value == 2 || value == 4 {
        Glow {
            alpha: Some(0.0),
            inset: 0.0,
        }
    } else {
        Glow {
            alpha: None,
            inset: 0.0,
        }
    }
}

pub fn footer() -> [Block; 5] {
    [
        Block::HowTo,
        Block::Rule,
        Block::Note,
        Block::Rule,
        Block::Credit,
    ]
}

pub fn intro() -> &'static [Piece] {
    &[
        Piece {
            text: "Join the numbers and get to the ",
            bold: false,
            url: None,
        },
        Piece {
            text: "2048 tile!",
            bold: true,
            url: None,
        },
    ]
}

pub fn how_to() -> &'static [Piece] {
    &[
        Piece {
            text: "HOW TO PLAY: ",
            bold: true,
            url: None,
        },
        Piece {
            text: "Use your ",
            bold: false,
            url: None,
        },
        Piece {
            text: "arrow keys",
            bold: true,
            url: None,
        },
        Piece {
            text: " to move the tiles. When two tiles with the same number touch, they ",
            bold: false,
            url: None,
        },
        Piece {
            text: "merge into one!",
            bold: true,
            url: None,
        },
    ]
}

pub fn note() -> &'static [Piece] {
    &[
        Piece {
            text: "NOTE: ",
            bold: true,
            url: None,
        },
        Piece {
            text: "With thanks to ",
            bold: false,
            url: None,
        },
        Piece {
            text: "Gabriele Cirulli.",
            bold: true,
            url: Some(CIRULLI),
        },
        Piece {
            text: " The original 2048 is at ",
            bold: false,
            url: None,
        },
        Piece {
            text: ORIGINAL,
            bold: true,
            url: Some(ORIGINAL),
        },
        Piece {
            text: ". This window is a desktop rewrite of that game.",
            bold: false,
            url: None,
        },
    ]
}

pub fn credit() -> &'static [Piece] {
    &[
        Piece {
            text: "Thanks to Gabriele Cirulli, whose 2048 this rewrite follows. Based on ",
            bold: false,
            url: None,
        },
        Piece {
            text: "1024 by Veewo Studio",
            bold: true,
            url: Some(VEEWO),
        },
        Piece {
            text: " and conceptually similar to ",
            bold: false,
            url: None,
        },
        Piece {
            text: "Threes by Asher Vollmer.",
            bold: true,
            url: Some(THREES),
        },
    ]
}

#[cfg(test)]
pub fn plain(pieces: &[Piece]) -> String {
    pieces.iter().map(|piece| piece.text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_and_wide_page_exceeds_900px() {
        assert!(!Layout::from_width(520.0).wide);
        assert!(Layout::from_width(520.1).wide);
        assert!(Layout::from_width(900.0).wide);
        let wide = Layout::from_width(900.0);
        assert!(wide.wide_floor() > 900.0);
        assert!((wide.column() - 500.0).abs() < f32::EPSILON);
        assert!((wide.cell() - 106.25).abs() < f32::EPSILON);
        assert!((wide.tile() - 107.0).abs() < f32::EPSILON);
        let narrow = Layout::from_width(520.0);
        assert!((narrow.column() - 280.0).abs() < f32::EPSILON);
        assert!((narrow.cell() - 57.5).abs() < f32::EPSILON);
        assert!((narrow.tile() - 58.0).abs() < f32::EPSILON);
        assert!((narrow.pad_x() - 20.0).abs() < f32::EPSILON);
        assert!((narrow.title() - 27.0).abs() < f32::EPSILON);
    }

    #[test]
    fn tile_positions_match_the_published_grid() {
        let wide = Layout::from_width(640.0);
        for cell in [0.0, 1.0, 1.5, 3.0] {
            assert!((wide.tile_pos(cell) - cell_px(cell)).abs() < 1e-3);
        }
        let narrow = Layout::from_width(400.0);
        assert!((narrow.tile_pos(0.0) - 10.0).abs() < 1e-3);
        assert!((narrow.tile_pos(1.0) - 77.0).abs() < 1e-3);
        assert!((narrow.tile_pos(2.0) - 145.0).abs() < 1e-3);
        assert!((narrow.tile_pos(3.0) - 212.0).abs() < 1e-3);
    }

    #[test]
    fn tile_text_sizes() {
        let wide = Layout::from_width(640.0);
        let narrow = Layout::from_width(400.0);
        for value in [2, 4, 8, 16, 32, 64] {
            assert_eq!(wide.tile_text(value), 55.0);
            assert_eq!(narrow.tile_text(value), 35.0);
        }
        for value in [128, 256, 512] {
            assert_eq!(wide.tile_text(value), 45.0);
            assert_eq!(narrow.tile_text(value), 25.0);
        }
        for value in [1024, 2048] {
            assert_eq!(wide.tile_text(value), 35.0);
            assert_eq!(narrow.tile_text(value), 15.0);
        }
        for value in [4096, 8192] {
            assert_eq!(wide.tile_text(value), 30.0);
            assert_eq!(narrow.tile_text(value), 10.0);
            assert_eq!(tile_fill(value), "#3c3a32");
        }
        assert_eq!(tile_ink(2), TEXT);
        assert_eq!(tile_ink(4), TEXT);
        assert_eq!(tile_ink(8), "#f9f6f2");
    }

    #[test]
    fn glow_stops_at_2048() {
        assert_eq!(glow(2).alpha, Some(0.0));
        assert_eq!(glow(4).alpha, Some(0.0));
        assert_eq!(glow(2).inset, 0.0);
        for value in [8, 16, 32, 64, 4096, 8192] {
            assert_eq!(glow(value).alpha, None, "{value}");
        }
        let lit = [
            (128, 0.2381, 0.14286),
            (256, 0.31746, 0.19048),
            (512, 0.39683, 0.23810),
            (1024, 0.47619, 0.28571),
            (2048, 0.55556, 0.33333),
        ];
        for (value, alpha, inset) in lit {
            let glow = glow(value);
            assert!((glow.alpha.unwrap() - alpha).abs() < 1e-6);
            assert!((glow.inset - inset).abs() < 1e-6);
        }
    }

    #[test]
    fn footer_order_and_links() {
        assert_eq!(
            footer(),
            [
                Block::HowTo,
                Block::Rule,
                Block::Note,
                Block::Rule,
                Block::Credit
            ]
        );
        assert_eq!(
            plain(how_to()),
            "HOW TO PLAY: Use your arrow keys to move the tiles. When two tiles with the same number touch, they merge into one!"
        );
        assert_eq!(
            plain(note()),
            "NOTE: With thanks to Gabriele Cirulli. The original 2048 is at https://gabrielecirulli.github.io/2048/. This window is a desktop rewrite of that game."
        );
        assert_eq!(
            plain(credit()),
            "Thanks to Gabriele Cirulli, whose 2048 this rewrite follows. Based on 1024 by Veewo Studio and conceptually similar to Threes by Asher Vollmer."
        );
        assert_eq!(
            note()
                .iter()
                .find(|piece| piece.url == Some(ORIGINAL))
                .map(|piece| piece.text),
            Some(ORIGINAL)
        );
        assert_eq!(
            note()
                .iter()
                .find(|piece| piece.text == "Gabriele Cirulli.")
                .map(|piece| piece.url),
            Some(Some(CIRULLI))
        );
        assert_eq!(
            credit()
                .iter()
                .find(|piece| piece.text == "1024 by Veewo Studio")
                .map(|piece| piece.url),
            Some(Some(VEEWO))
        );
        assert_eq!(
            credit()
                .iter()
                .find(|piece| piece.text == "Threes by Asher Vollmer.")
                .map(|piece| piece.url),
            Some(Some(THREES))
        );
        assert!(how_to().iter().all(|piece| piece.url.is_none()));
    }

    #[test]
    fn clear_sans_files_and_license() {
        assert!(CLEAR_SANS_REGULAR
            .windows(b"Clear Sans".len())
            .any(|w| w == b"Clear Sans"));
        assert!(CLEAR_SANS_BOLD
            .windows(b"Clear Sans".len())
            .any(|w| w == b"Clear Sans"));
        assert!(CLEAR_SANS_REGULAR
            .windows(b"Regular".len())
            .any(|w| w == b"Regular"));
        assert!(CLEAR_SANS_BOLD.windows(b"Bold".len()).any(|w| w == b"Bold"));
        assert!(!CLEAR_SANS_REGULAR
            .windows(b"Bold".len())
            .any(|w| w == b"Bold"));
        assert!(CLEAR_SANS_LICENSE.contains("Apache License"));
        assert!(CLEAR_SANS_LICENSE.contains("Version 2.0"));
    }

    #[test]
    fn apple_touch_icon_is_152_white_on_gold() {
        use bevy::asset::RenderAssetUsages;
        use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};

        let image = Image::from_buffer(
            APPLE_TOUCH_ICON,
            ImageType::Extension("png"),
            CompressedImageFormats::default(),
            false,
            ImageSampler::default(),
            RenderAssetUsages::MAIN_WORLD,
        )
        .expect("apple-touch icon decodes");
        let size = image.texture_descriptor.size;
        assert_eq!((size.width, size.height), (152, 152));
        let pixels = image.data.expect("rgba pixels");
        assert_eq!(pixels.len(), 152 * 152 * 4);
        let corner = &pixels[0..4];
        assert!(
            corner[0] > 220
                && corner[1] > 170
                && corner[1] < 220
                && corner[2] < 30
                && corner[3] == 255,
            "corner should be gold, got {corner:?}"
        );
        assert!(pixels
            .chunks(4)
            .any(|px| px[0] > 250 && px[1] > 250 && px[2] > 245));
    }
}
