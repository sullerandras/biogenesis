//! The few `java.awt` geometry classes the simulation uses, with Java's exact arithmetic
//! (same operation order, same edge cases). Method names carry the Java parameter types
//! (`i` int, `d` double, `R` Rectangle, `L` Line2D, `P` Point2D) because Java overloads them.
use super::jmath;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(C)]
pub struct Rectangle {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

const OUT_LEFT: i32 = 1;
const OUT_TOP: i32 = 2;
const OUT_RIGHT: i32 = 4;
const OUT_BOTTOM: i32 = 8;

impl Rectangle {
    pub const NULL: Rectangle = Rectangle { x: 0, y: 0, width: 0, height: 0 };
    #[inline(always)]
    pub const fn new_() -> Rectangle {
        Rectangle { x: 0, y: 0, width: 0, height: 0 }
    }
    #[inline(always)]
    pub const fn new_iiii(x: i32, y: i32, width: i32, height: i32) -> Rectangle {
        Rectangle { x, y, width, height }
    }
    #[inline(always)]
    pub fn setBounds_iiii(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
    }
    #[inline(always)]
    pub fn setBounds_R(&mut self, r: Rectangle) {
        *self = r;
    }
    #[inline(always)]
    pub fn getMinX_(&self) -> f64 {
        self.x as f64
    }
    #[inline(always)]
    pub fn getMinY_(&self) -> f64 {
        self.y as f64
    }
    #[inline(always)]
    pub fn getMaxX_(&self) -> f64 {
        self.x as f64 + self.width as f64
    }
    #[inline(always)]
    pub fn getMaxY_(&self) -> f64 {
        self.y as f64 + self.height as f64
    }
    /// `Rectangle.intersects(Rectangle)`, including its integer-overflow rules.
    #[inline(always)]
    pub fn intersects_R(&self, r: Rectangle) -> bool {
        let (mut tw, mut th, mut rw, mut rh) = (self.width, self.height, r.width, r.height);
        if rw <= 0 || rh <= 0 || tw <= 0 || th <= 0 {
            return false;
        }
        let (tx, ty, rx, ry) = (self.x, self.y, r.x, r.y);
        rw = rw.wrapping_add(rx);
        rh = rh.wrapping_add(ry);
        tw = tw.wrapping_add(tx);
        th = th.wrapping_add(ty);
        (rw < rx || rw > tx) && (rh < ry || rh > ty) && (tw < tx || tw > rx) && (th < ty || th > ry)
    }
    /// `Rectangle.contains(int, int)`.
    #[inline]
    pub fn contains_ii(&self, px: i32, py: i32) -> bool {
        let (mut w, mut h) = (self.width, self.height);
        if (w | h) < 0 {
            return false;
        }
        let (x, y) = (self.x, self.y);
        if px < x || py < y {
            return false;
        }
        w = w.wrapping_add(x);
        h = h.wrapping_add(y);
        (w < x || w > px) && (h < y || h > py)
    }
    /// `Rectangle.outcode(double, double)`.
    #[inline(always)]
    fn outcode(&self, x: f64, y: f64) -> i32 {
        let mut out = 0;
        if self.width <= 0 {
            out |= OUT_LEFT | OUT_RIGHT;
        } else if x < self.x as f64 {
            out |= OUT_LEFT;
        } else if x > self.x as f64 + self.width as f64 {
            out |= OUT_RIGHT;
        }
        if self.height <= 0 {
            out |= OUT_TOP | OUT_BOTTOM;
        } else if y < self.y as f64 {
            out |= OUT_TOP;
        } else if y > self.y as f64 + self.height as f64 {
            out |= OUT_BOTTOM;
        }
        out
    }
    /// `Rectangle2D.intersectsLine(Line2D)`.
    #[inline]
    pub fn intersectsLine_L(&self, l: Line2D) -> bool {
        let (mut x1, mut y1, x2, y2) = (l.x1, l.y1, l.x2, l.y2);
        let out2 = self.outcode(x2, y2);
        if out2 == 0 {
            return true;
        }
        loop {
            let out1 = self.outcode(x1, y1);
            if out1 == 0 {
                break;
            }
            if (out1 & out2) != 0 {
                return false;
            }
            if (out1 & (OUT_LEFT | OUT_RIGHT)) != 0 {
                let mut x = self.x as f64;
                if (out1 & OUT_RIGHT) != 0 {
                    x += self.width as f64;
                }
                y1 = y1 + (x - x1) * (y2 - y1) / (x2 - x1);
                x1 = x;
            } else {
                let mut y = self.y as f64;
                if (out1 & OUT_BOTTOM) != 0 {
                    y += self.height as f64;
                }
                x1 = x1 + (y - y1) * (x2 - x1) / (y2 - y1);
                y1 = y;
            }
        }
        true
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}
impl Point2D {
    pub const NULL: Point2D = Point2D { x: 0.0, y: 0.0 };
    #[inline(always)]
    pub fn new_dd(x: f64, y: f64) -> Point2D {
        Point2D { x, y }
    }
    #[inline(always)]
    pub fn getX_(&self) -> f64 {
        self.x
    }
    #[inline(always)]
    pub fn getY_(&self) -> f64 {
        self.y
    }
    #[inline(always)]
    pub fn distanceSq_P(&self, pt: Point2D) -> f64 {
        let px = pt.x - self.x;
        let py = pt.y - self.y;
        px * px + py * py
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub const NULL: Point = Point { x: 0, y: 0 };
    #[inline(always)]
    pub fn new_ii(x: i32, y: i32) -> Point {
        Point { x, y }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Dimension {
    pub width: i32,
    pub height: i32,
}

/// `Line2D.Double` and Biogenesis' `ExLine2DDouble`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Line2D {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

/// `Line2D.relativeCCW`.
#[inline(always)]
pub fn relative_ccw(x1: f64, y1: f64, mut x2: f64, mut y2: f64, mut px: f64, mut py: f64) -> i32 {
    x2 -= x1;
    y2 -= y1;
    px -= x1;
    py -= y1;
    let mut ccw = px * y2 - py * x2;
    if ccw == 0.0 {
        ccw = px * x2 + py * y2;
        if ccw > 0.0 {
            px -= x2;
            py -= y2;
            ccw = px * x2 + py * y2;
            if ccw < 0.0 {
                ccw = 0.0;
            }
        }
    }
    if ccw < 0.0 {
        -1
    } else if ccw > 0.0 {
        1
    } else {
        0
    }
}

/// `Line2D.linesIntersect`.
#[inline(always)]
pub fn lines_intersect(x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64, x4: f64, y4: f64) -> bool {
    (relative_ccw(x1, y1, x2, y2, x3, y3) * relative_ccw(x1, y1, x2, y2, x4, y4) <= 0)
        && (relative_ccw(x3, y3, x4, y4, x1, y1) * relative_ccw(x3, y3, x4, y4, x2, y2) <= 0)
}

impl Line2D {
    pub const NULL: Line2D = Line2D { x1: 0.0, y1: 0.0, x2: 0.0, y2: 0.0 };
    #[inline(always)]
    pub fn new_() -> Line2D {
        Line2D::NULL
    }
    #[inline(always)]
    pub fn setLine_dddd(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.x1 = x1;
        self.y1 = y1;
        self.x2 = x2;
        self.y2 = y2;
    }
    #[inline(always)]
    pub fn getX1_(&self) -> f64 {
        self.x1
    }
    #[inline(always)]
    pub fn getY1_(&self) -> f64 {
        self.y1
    }
    #[inline(always)]
    pub fn getX2_(&self) -> f64 {
        self.x2
    }
    #[inline(always)]
    pub fn getY2_(&self) -> f64 {
        self.y2
    }
    #[inline(always)]
    pub fn getP1_(&self) -> Point2D {
        Point2D { x: self.x1, y: self.y1 }
    }
    #[inline(always)]
    pub fn getP2_(&self) -> Point2D {
        Point2D { x: self.x2, y: self.y2 }
    }
    #[inline(always)]
    pub fn intersectsLine_L(&self, l: Line2D) -> bool {
        lines_intersect(l.x1, l.y1, l.x2, l.y2, self.x1, self.y1, self.x2, self.y2)
    }
    /// `ExLine2DDouble.getIntersection`.
    #[inline]
    pub fn getIntersection_L(&self, l: Line2D) -> Point2D {
        let (x1, y1, x2, y2) = (self.x1, self.y1, self.x2, self.y2);
        let d = (l.x1 - l.x2) * (y2 - y1) + (x2 - x1) * (l.y2 - l.y1);
        if d < 0.0000001 {
            // Parallel or the same straight line
            return Point2D { x: (x1 + x2 + l.x1 + l.x2) / 4.0, y: (y1 + y2 + l.y1 + l.y2) / 4.0 };
        }
        let t = ((l.x1 - x1) * (y2 - y1) + (x2 - x1) * (y1 - l.y1)) / d;
        Point2D { x: l.x1 + t * (l.x2 - l.x1), y: l.y1 + t * (l.y2 - l.y1) }
    }
}

/// Biogenesis' `Vector2D` (polar vector).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vector2D {
    pub _modulus: f64,
    pub _theta: f64,
}
impl Vector2D {
    pub const NULL: Vector2D = Vector2D { _modulus: 0.0, _theta: 0.0 };
    #[inline(always)]
    pub fn new_() -> Vector2D {
        Vector2D::NULL
    }
    pub fn getX_(&self) -> f64 {
        self._modulus * jmath::cos_d(self._theta)
    }
    pub fn getY_(&self) -> f64 {
        self._modulus * jmath::sin_d(self._theta)
    }
    #[inline(always)]
    pub fn setPolar_dd(&mut self, modulus: f64, theta: f64) {
        self._modulus = modulus;
        self._theta = theta;
    }
    #[inline(always)]
    pub fn setModulus_d(&mut self, modulus: f64) {
        self._modulus = modulus;
    }
    #[inline(always)]
    pub fn setTheta_d(&mut self, theta: f64) {
        self._theta = theta;
    }
    #[inline(always)]
    pub fn getModulus_(&self) -> f64 {
        self._modulus
    }
    #[inline(always)]
    pub fn getTheta_(&self) -> f64 {
        self._theta
    }
    #[inline(always)]
    pub fn addDegree_d(&mut self, theta: f64) {
        self._theta += theta;
    }
    #[inline(always)]
    pub fn invertX_(&mut self) {
        self._theta = std::f64::consts::PI - self._theta;
    }
    #[inline(always)]
    pub fn invertY_(&mut self) {
        self._theta = 2.0 * std::f64::consts::PI - self._theta;
    }
}
