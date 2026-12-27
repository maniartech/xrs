//! Go `engineering/complex_func.go`.
//!
//! The trigonometric and log functions are Go's `math/cmplx`, and `/` and
//! `*` are Go's complex operators, all ported in
//! [`crate::go::math::cmplx`].

use crate::go::math::cmplx::{ccos, ccosh, ccot, clog, clog10, csin, csinh, ctan, div, mul};
use crate::{Complex, Error, Result};

/// Go `engineering.Complex`.
///
/// Go signature: `func Complex(realNum, imaginaryNum float64) complex128`
pub fn complex(real_num: f64, imaginary_num: f64) -> Result<Complex> {
    Ok(Complex {
        re: real_num,
        im: imaginary_num,
    })
}

/// Go `engineering.IMCSC`. IMCSC returns the cosecant of the complex number.
///
/// Go signature: `func IMCSC(x complex128) complex128`
///
/// `1 / sin(x)`, with Go's complex division (no error for a zero sine).
pub fn imcsc(x: Complex) -> Result<Complex> {
    Ok(div(Complex { re: 1.0, im: 0.0 }, csin(x)))
}

/// Go `engineering.IMConjugate`. IMConjugate returns the complex conjugate of a complex number.
///
/// Go signature: `func IMConjugate(input complex128) complex128`
pub fn im_conjugate(input: Complex) -> Result<Complex> {
    Ok(Complex {
        re: input.re,
        im: -input.im,
    })
}

/// Go `engineering.IMCos`. IMCos returns the cosine of the complex number.
///
/// Go signature: `func IMCos(x complex128) complex128`
pub fn im_cos(x: Complex) -> Result<Complex> {
    Ok(ccos(x))
}

/// Go `engineering.IMCosh`. IMCosh returns the hyperbolic cosine of the complex number.
///
/// Go signature: `func IMCosh(x complex128) complex128`
pub fn im_cosh(x: Complex) -> Result<Complex> {
    Ok(ccosh(x))
}

/// Go `engineering.IMCot`. IMCot returns the cotangent of the complex number.
///
/// Go signature: `func IMCot(x complex128) complex128`
pub fn im_cot(x: Complex) -> Result<Complex> {
    Ok(ccot(x))
}

/// Go `engineering.IMDiv`. IMDiv returns divison of two complex numbers (x / y).
///
/// Go signature: `func IMDiv(x complex128, y complex128) (complex128, error)`
///
/// `divide-by-zero` when `y` is 0 (either sign).
pub fn im_div(x: Complex, y: Complex) -> Result<Complex> {
    if y.re == 0.0 && y.im == 0.0 {
        return Err(Error::divide_by_zero());
    }
    Ok(div(x, y))
}

/// Go `engineering.IMLN`. IMLN returns the Natural Logarithm of the complex number.
///
/// Go signature: `func IMLN(x complex128) complex128`
pub fn imln(x: Complex) -> Result<Complex> {
    Ok(clog(x))
}

/// Go `engineering.IMLog10`. IMLog10 returns the Logarithm 10 of the complex number.
///
/// Go signature: `func IMLog10(x complex128) complex128`
pub fn im_log10(x: Complex) -> Result<Complex> {
    Ok(clog10(x))
}

/// Go `engineering.IMProduct`. IMSum returns summation of complex numbers
///
/// Go signature: `func IMProduct(x []complex128) complex128`
///
/// 0 for no numbers.
pub fn im_product(x: &[Complex]) -> Result<Complex> {
    let Some((first, rest)) = x.split_first() else {
        return Ok(Complex::default());
    };
    Ok(rest.iter().fold(*first, |p, &v| mul(p, v)))
}

/// Go `engineering.IMReal`. IMReal returns the real coefficient of a complex number.
///
/// Go signature: `func IMReal(input complex128) float64`
pub fn im_real(input: Complex) -> Result<f64> {
    Ok(input.re)
}

/// Go `engineering.IMSin`. IMSin returns the sine of the complex number.
///
/// Go signature: `func IMSin(x complex128) complex128`
pub fn im_sin(x: Complex) -> Result<Complex> {
    Ok(csin(x))
}

/// Go `engineering.IMSinh`. IMSinh returns the hyperbolic sine of the complex number.
///
/// Go signature: `func IMSinh(x complex128) complex128`
pub fn im_sinh(x: Complex) -> Result<Complex> {
    Ok(csinh(x))
}

/// Go `engineering.IMSub`. IMSub returns summation of two complex numbers (x + y).
///
/// Go signature: `func IMSub(x complex128, y complex128) complex128`
pub fn im_sub(x: Complex, y: Complex) -> Result<Complex> {
    Ok(Complex {
        re: x.re - y.re,
        im: x.im - y.im,
    })
}

/// Go `engineering.IMSum`. IMSum returns summation of complex numbers.
///
/// Go signature: `func IMSum(x []complex128) complex128`
pub fn im_sum(x: &[Complex]) -> Result<Complex> {
    Ok(x.iter().fold(Complex::default(), |s, v| Complex {
        re: s.re + v.re,
        im: s.im + v.im,
    }))
}

/// Go `engineering.IMTan`. IMTan returns the tangent of the complex number.
///
/// Go signature: `func IMTan(x complex128) complex128`
pub fn im_tan(x: Complex) -> Result<Complex> {
    Ok(ctan(x))
}

/// Go `engineering.ImAbs`. IMAbs returns the absolute value of the complex number.
///
/// Go signature: `func ImAbs(x complex128) float64`
///
/// `sqrt(re² + im²)`, as xlib computes it (not `hypot`, so it can overflow).
pub fn im_abs(x: Complex) -> Result<f64> {
    Ok((x.re * x.re + x.im * x.im).sqrt())
}

/// Go `engineering.ImArgument`. IMArgument returns the argument of the complex number.
///
/// Go signature: `func ImArgument(x complex128) float64`
pub fn im_argument(x: Complex) -> Result<f64> {
    Ok(crate::go::math::atan2(x.im, x.re))
}

/// Go `engineering.Imaginary`. Imaginary returns the imaginary coefficient of a complex number.
///
/// Go signature: `func Imaginary(input complex128) float64`
pub fn imaginary(input: Complex) -> Result<f64> {
    Ok(input.im)
}
