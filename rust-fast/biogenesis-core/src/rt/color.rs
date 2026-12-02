//! `java.awt.Color` as a packed ARGB value (0xFFRRGGBB). 0 stands for Java's null.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(transparent)]
pub struct Color(pub u32);

impl Color {
    pub const NULL: Color = Color(0);
    pub const WHITE: Color = Color::new_iii(255, 255, 255);
    pub const LIGHT_GRAY: Color = Color::new_iii(192, 192, 192);
    pub const GRAY: Color = Color::new_iii(128, 128, 128);
    pub const DARK_GRAY: Color = Color::new_iii(64, 64, 64);
    pub const BLACK: Color = Color::new_iii(0, 0, 0);
    pub const RED: Color = Color::new_iii(255, 0, 0);
    pub const PINK: Color = Color::new_iii(255, 175, 175);
    pub const ORANGE: Color = Color::new_iii(255, 200, 0);
    pub const YELLOW: Color = Color::new_iii(255, 255, 0);
    pub const GREEN: Color = Color::new_iii(0, 255, 0);
    pub const MAGENTA: Color = Color::new_iii(255, 0, 255);
    pub const CYAN: Color = Color::new_iii(0, 255, 255);
    pub const BLUE: Color = Color::new_iii(0, 0, 255);

    #[inline(always)]
    pub const fn new_iii(r: i32, g: i32, b: i32) -> Color {
        Color(0xFF00_0000 | ((r as u32 & 255) << 16) | ((g as u32 & 255) << 8) | (b as u32 & 255))
    }
    #[inline(always)]
    pub fn is_null(self) -> bool {
        self.0 == 0
    }
    /// `Color.equals(Object)`: equal ARGB values. Calling it on null is a NullPointerException.
    #[inline(always)]
    pub fn equals_X(self, o: Color) -> bool {
        if self.0 == 0 {
            null_color()
        }
        self.0 == o.0
    }
    #[inline(always)]
    pub fn getRed_(self) -> i32 {
        ((self.0 >> 16) & 255) as i32
    }
    #[inline(always)]
    pub fn getGreen_(self) -> i32 {
        ((self.0 >> 8) & 255) as i32
    }
    #[inline(always)]
    pub fn getBlue_(self) -> i32 {
        (self.0 & 255) as i32
    }
    #[inline(always)]
    pub fn getRGB_(self) -> i32 {
        self.0 as i32
    }
}

#[cold]
#[inline(never)]
fn null_color() -> ! {
    panic!("java.lang.NullPointerException (Color)")
}
