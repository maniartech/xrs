//! gonum `cephes/igami.go`: the inverse of the upper incomplete gamma
//! function.

use super::igam::igam_c;
use super::ndtri::ndtri;
use super::unity::lgam;
use super::{MACH_EP, MAX_LOG, out_of_bounds};
use crate::Result;
use crate::go::math::{exp, inf, log};

/// Cephes `IgamI(a, p)`: the `x` with `IgamC(a, x) = p`.
pub(super) fn igam_i(a: f64, p: f64) -> Result<f64> {
    let mut x0 = f64::MAX;
    let mut yl = 0.0;
    let mut x1 = 0.0;
    let mut yh = 1.0;
    let dithresh = 5.0 * MACH_EP;
    if p < 0.0 || p > 1.0 || a <= 0.0 {
        return Err(out_of_bounds());
    }
    if p == 0.0 {
        return Ok(inf(1));
    }
    if p == 1.0 {
        return Ok(0.0);
    }
    let mut d = 1.0 / (9.0 * a);
    let mut y = 1.0 - d - ndtri(p)? * d.sqrt();
    let mut x = a * y * y * y;
    let mut lgm = lgam(a);
    for _ in 0..10 {
        if x > x0 || x < x1 {
            break;
        }
        y = igam_c(a, x)?;
        if y < yl || y > yh {
            break;
        }
        if y < p {
            x0 = x;
            yl = y;
        } else {
            x1 = x;
            yh = y;
        }
        d = (a - 1.0) * log(x) - x - lgm;
        if d < -MAX_LOG {
            break;
        }
        d = -exp(d);
        d = (y - p) / d;
        if (d / x).abs() < MACH_EP {
            return Ok(x);
        }
        x -= d;
    }
    d = 0.0625;
    if x0 == f64::MAX {
        if x <= 0.0 {
            x = 1.0;
        }
        while x0 == f64::MAX {
            x *= 1.0 + d;
            y = igam_c(a, x)?;
            if y < p {
                x0 = x;
                yl = y;
                break;
            }
            d += d;
        }
    }
    d = 0.5;
    let mut dir = 0;
    for _ in 0..400 {
        x = x1 + d * (x0 - x1);
        y = igam_c(a, x)?;
        lgm = (x0 - x1) / (x1 + x0);
        if lgm.abs() < dithresh {
            break;
        }
        lgm = (y - p) / p;
        if lgm.abs() < dithresh {
            break;
        }
        if x <= 0.0 {
            break;
        }
        if y >= p {
            x1 = x;
            yh = y;
            if dir < 0 {
                dir = 0;
                d = 0.5;
            } else if dir > 1 {
                d = 0.5 * d + 0.5;
            } else {
                d = (p - yl) / (yh - yl);
            }
            dir += 1;
        } else {
            x0 = x;
            yl = y;
            if dir > 0 {
                dir = 0;
                d = 0.5;
            } else if dir < -1 {
                d *= 0.5;
            } else {
                d = (p - yl) / (yh - yl);
            }
            dir -= 1;
        }
    }
    Ok(x)
}
