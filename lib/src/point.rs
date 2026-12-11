use core::fmt::Display;
use std::{ops, str::FromStr};

#[derive(Debug, Eq, PartialEq, Copy, Clone, Ord, PartialOrd, Hash)]
pub struct Point2d<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point2d<T> {
    pub fn from(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T> Default for Point2d<T>
where
    T: Default,
{
    fn default() -> Self {
        Self {
            x: T::default(),
            y: T::default(),
        }
    }
}

impl<T> ops::Add<Point2d<T>> for Point2d<T>
where
    T: ops::Add<Output = T>,
{
    type Output = Point2d<T>;

    fn add(self, rhs: Point2d<T>) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T> ops::Sub<Point2d<T>> for Point2d<T>
where
    T: ops::Sub<Output = T>,
{
    type Output = Point2d<T>;

    fn sub(self, rhs: Point2d<T>) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T> ops::Mul<T> for Point2d<T>
where
    T: ops::Mul<Output = T> + Copy,
{
    type Output = Point2d<T>;

    fn mul(self, rhs: T) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl<T> ops::Div<T> for Point2d<T>
where
    T: ops::Div<Output = T> + Copy,
{
    type Output = Point2d<T>;

    fn div(self, rhs: T) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl<T> ops::Neg for Point2d<T>
where
    T: ops::Neg<Output = T>,
{
    type Output = Point2d<T>;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl<T> From<(T, T)> for Point2d<T> {
    fn from((x, y): (T, T)) -> Self {
        Self { x, y }
    }
}

impl<T> TryFrom<&str> for Point2d<T>
where
    T: FromStr,
{
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.split_once(",") {
            Some((x, y)) => Ok(Self {
                x: x.trim()
                    .parse()
                    .map_err(|_| "Unable to parse x coordinate")?,
                y: y.trim()
                    .parse()
                    .map_err(|_| "Unable to parse y coordinate")?,
            }),
            None => Err("Point2d format must be: x,y"),
        }
    }
}

impl<T> Display for Point2d<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}
