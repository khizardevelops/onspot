// SPDX-License-Identifier: AGPL-3.0-or-later

//! Text sized to its length (`lib/utils/fitText.ts`): short takes read
//! large, longer ones shrink toward a floor so the card keeps its height.

/// How a block of text is fitted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitText {
    /// The smallest size in points; below it the block grows taller instead.
    pub min: f32,
    /// The largest size, for short text.
    pub max: f32,
    /// The height the text should fill before the block has to grow.
    pub target_height: f32,
    /// The face's average glyph advance in em, spaces included.
    pub advance: f32,
    /// Line height as a multiple of the font size.
    pub line_height: f32,
}

/// Word wrapping leaves ragged line ends: about 8% of each line goes unused.
const RAGGED_LINE_SHARE: f32 = 1.08;

impl FitText {
    /// The font size that lets `chars` characters fill about `target_height`
    /// at `width` points, clamped to `min..=max` and rounded to half points
    /// (`fitFontSize`). At size `s` the text needs `chars · s² · advance ·
    /// line_height` of area, which is solved for `width × target_height`.
    pub fn font_size(&self, chars: usize, width: f32) -> f32 {
        if chars == 0 || width <= 0.0 {
            return self.max;
        }
        let area_per_char = self.advance * self.line_height * RAGGED_LINE_SHARE;
        let size = ((width * self.target_height) / (chars as f32 * area_per_char)).sqrt();
        (size.clamp(self.min, self.max) * 2.0).round() / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIT: FitText = FitText {
        min: 15.0,
        max: 24.0,
        target_height: 190.0,
        advance: 0.47,
        line_height: 1.6,
    };

    #[test]
    fn short_text_reads_large_and_long_text_stops_at_the_floor() {
        assert_eq!(FIT.font_size(20, 760.0), 24.0);
        assert_eq!(FIT.font_size(1200, 760.0), 15.0);
        assert_eq!(FIT.font_size(0, 760.0), 24.0);
        assert_eq!(FIT.font_size(380, 760.0), 21.5);
    }
}
