//! gonum `cephes/incbi.go`: the inverse of the regularized incomplete beta
//! function.
//!
//! Go's version jumps between three labels with `goto` (`ihalve`, `newt` and
//! `done`). Here each label is a [`Label`], and a loop runs the one it's
//! told to, so every jump is one `label = ...; continue`.

use super::incbeta::incbet;
use super::ndtri::ndtri;
use super::unity::lgam;
use super::{MACH_EP, MAX_LOG, MIN_LOG};
use crate::Result;
use crate::go::math::{exp, log};

#[derive(Clone, Copy)]
enum Label {
    /// Interval halving.
    Ihalve,
    /// Newton's method.
    Newt,
    /// Undo the swap of `a` and `b`, and return.
    Done,
}

/// Cephes `Incbi(a, b, y)`: the `x` with `Incbet(a, b, x) = y`.
// The state is Go's `var` block, every value starting at zero, so the jumps
// between labels see the same values as Go's; some zeros are overwritten
// before they're read.
#[allow(clippy::too_many_lines, clippy::similar_names, unused_assignments)]
pub(super) fn incbi(aa: f64, bb: f64, yy0: f64) -> Result<f64> {
    if yy0 <= 0.0 {
        return Ok(0.0);
    }
    if yy0 >= 1.0 {
        return Ok(1.0);
    }
    let (mut a, mut b, mut y0, mut d, mut y, mut x) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut lgm, mut yp, mut di, mut dithresh, mut xt) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut x0, mut yl, mut x1, mut yh) = (0.0, 0.0, 1.0, 1.0);
    let mut rflg = false;
    let mut dir = 0;
    let mut nflg = false;

    let mut label;
    if aa <= 1.0 || bb <= 1.0 {
        dithresh = 1.0e-6;
        a = aa;
        b = bb;
        y0 = yy0;
        x = a / (a + b);
        y = incbet(a, b, x)?;
        label = Label::Ihalve;
    } else {
        dithresh = 1.0e-4;
        yp = -ndtri(yy0)?;
        if yy0 > 0.5 {
            rflg = true;
            a = bb;
            b = aa;
            y0 = 1.0 - yy0;
            yp = -yp;
        } else {
            a = aa;
            b = bb;
            y0 = yy0;
        }
        lgm = (yp * yp - 3.0) / 6.0;
        x = 2.0 / (1.0 / (2.0 * a - 1.0) + 1.0 / (2.0 * b - 1.0));
        d = yp * (x + lgm).sqrt() / x
            - (1.0 / (2.0 * b - 1.0) - 1.0 / (2.0 * a - 1.0)) * (lgm + 5.0 / 6.0 - 2.0 / (3.0 * x));
        d *= 2.0;
        if d < MIN_LOG {
            x = 0.0;
            label = Label::Done;
        } else {
            x = a / (a + b * exp(d));
            y = incbet(a, b, x)?;
            yp = (y - y0) / y0;
            label = if yp.abs() < 0.2 {
                Label::Newt
            } else {
                Label::Ihalve
            };
        }
    }

    loop {
        match label {
            Label::Ihalve => {
                dir = 0;
                di = 0.5;
                let mut jump = None;
                for i in 0..100 {
                    if i != 0 {
                        x = x0 + di * (x1 - x0);
                        if x == 1.0 {
                            x = 1.0 - MACH_EP;
                        }
                        if x == 0.0 {
                            di = 0.5;
                            x = x0 + di * (x1 - x0);
                            if x == 0.0 {
                                jump = Some(Label::Done);
                                break;
                            }
                        }
                        y = incbet(a, b, x)?;
                        yp = (x1 - x0) / (x1 + x0);
                        if yp.abs() < dithresh {
                            jump = Some(Label::Newt);
                            break;
                        }
                        yp = (y - y0) / y0;
                        if yp.abs() < dithresh {
                            jump = Some(Label::Newt);
                            break;
                        }
                    }
                    if y < y0 {
                        x0 = x;
                        yl = y;
                        if dir < 0 {
                            dir = 0;
                            di = 0.5;
                        } else if dir > 3 {
                            di = 1.0 - (1.0 - di) * (1.0 - di);
                        } else if dir > 1 {
                            di = 0.5 * di + 0.5;
                        } else {
                            di = (y0 - y) / (yh - yl);
                        }
                        dir += 1;
                        if x0 > 0.75 {
                            if rflg {
                                rflg = false;
                                a = aa;
                                b = bb;
                                y0 = yy0;
                            } else {
                                rflg = true;
                                a = bb;
                                b = aa;
                                y0 = 1.0 - yy0;
                            }
                            x = 1.0 - x;
                            y = incbet(a, b, x)?;
                            x0 = 0.0;
                            yl = 0.0;
                            x1 = 1.0;
                            yh = 1.0;
                            jump = Some(Label::Ihalve);
                            break;
                        }
                    } else {
                        x1 = x;
                        if rflg && x1 < MACH_EP {
                            x = 0.0;
                            jump = Some(Label::Done);
                            break;
                        }
                        yh = y;
                        if dir > 0 {
                            dir = 0;
                            di = 0.5;
                        } else if dir < -3 {
                            di *= di;
                        } else if dir < -1 {
                            di *= 0.5;
                        } else {
                            di = (y - y0) / (yh - yl);
                        }
                        dir -= 1;
                    }
                }
                label = match jump {
                    Some(l) => l,
                    None if x0 >= 1.0 => {
                        x = 1.0 - MACH_EP;
                        Label::Done
                    }
                    None if x <= 0.0 => {
                        x = 0.0;
                        Label::Done
                    }
                    None => Label::Newt,
                };
            }
            Label::Newt => {
                if nflg {
                    label = Label::Done;
                    continue;
                }
                nflg = true;
                lgm = lgam(a + b) - lgam(a) - lgam(b);
                let mut done = false;
                for i in 0..8 {
                    if i != 0 {
                        y = incbet(a, b, x)?;
                    }
                    if y < yl {
                        x = x0;
                        y = yl;
                    } else if y > yh {
                        x = x1;
                        y = yh;
                    } else if y < y0 {
                        x0 = x;
                        yl = y;
                    } else {
                        x1 = x;
                        yh = y;
                    }
                    if x == 1.0 || x == 0.0 {
                        break;
                    }
                    d = (a - 1.0) * log(x) + (b - 1.0) * log(1.0 - x) + lgm;
                    if d < MIN_LOG {
                        done = true;
                        break;
                    }
                    if d > MAX_LOG {
                        break;
                    }
                    d = exp(d);
                    d = (y - y0) / d;
                    xt = x - d;
                    if xt <= x0 {
                        y = (x - x0) / (x1 - x0);
                        xt = x0 + 0.5 * y * (x - x0);
                        if xt <= 0.0 {
                            break;
                        }
                    }
                    if xt >= x1 {
                        y = (x1 - x) / (x1 - x0);
                        xt = x1 - 0.5 * y * (x1 - x);
                        if xt >= 1.0 {
                            break;
                        }
                    }
                    x = xt;
                    if (d / x).abs() < 128.0 * MACH_EP {
                        done = true;
                        break;
                    }
                }
                if done {
                    label = Label::Done;
                } else {
                    // Did not converge.
                    dithresh = 256.0 * MACH_EP;
                    label = Label::Ihalve;
                }
            }
            Label::Done => {
                if rflg {
                    if x <= MACH_EP {
                        x = 1.0 - MACH_EP;
                    } else {
                        x = 1.0 - x;
                    }
                }
                return Ok(x);
            }
        }
    }
}
