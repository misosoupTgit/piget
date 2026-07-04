//! # piget
//!
//! A fast and efficient multi-precision Pi calculation library using Chudnovsky's algorithm and binary splitting.

use ibig::{IBig, UBig};

const CHUD_A: u64 = 13591409;
const CHUD_B: u64 = 545140134;
const CHUD_C3_OVER_24: u64 = 10939058860032000;
const CHUD_FACTOR: u64 = 426880;
const SQRT_TARGET: u64 = 10005;

const DIGITS_PER_TERM: f64 = 14.18164715822904;

const INIT_SQRT_GUESS: u64 = 10002499687579;
const INIT_SQRT_PREC: usize = 11;
const BASE_TEN: u64 = 10;

struct SplitResult {
    p: IBig,
    q: IBig,
    t: IBig,
}

fn chudnovsky_term(n: u64) -> SplitResult {
    let n_big = IBig::from(n);
    let term1: IBig = &n_big * 6 - IBig::from(5);
    let term2: IBig = &n_big * 2 - IBig::from(1);
    let term3: IBig = &n_big * 6 - IBig::from(1);

    let p = -((&term1 * &term2) * &term3);
    let q: IBig = &n_big * &n_big * &n_big * IBig::from(CHUD_C3_OVER_24);
    let t: IBig = &p * (&n_big * IBig::from(CHUD_B) + IBig::from(CHUD_A));
    SplitResult { p, q, t }
}

fn binary_split(a: u64, b: u64) -> SplitResult {
    if b - a == 1 {
        chudnovsky_term(b)
    } else {
        let mid = a + (b - a) / 2;
        let (left, right) = if b - a > 5000 {
            rayon::join(|| binary_split(a, mid), || binary_split(mid, b))
        } else {
            (binary_split(a, mid), binary_split(mid, b))
        };

        let p = &left.p * &right.p;
        let q = &left.q * &right.q;
        let t = &left.t * &right.q + &left.p * &right.t;
        SplitResult { p, q, t }
    }
}

fn sqrt_10005_scaled(prec: usize) -> UBig {
    let mut x = UBig::from(INIT_SQRT_GUESS);
    let mut current_prec = INIT_SQRT_PREC;
    let target = UBig::from(SQRT_TARGET);
    let mut ten_pow_current = UBig::from(BASE_TEN).pow(INIT_SQRT_PREC);

    while current_prec < prec {
        let next_prec = std::cmp::min(current_prec * 2, prec);
        let shift = next_prec - current_prec;

        let ten_pow_shift = UBig::from(BASE_TEN).pow(shift);
        let ten_pow_next = &ten_pow_current * &ten_pow_shift;

        let x_shifted = &x * &ten_pow_shift;
        let a = &target * &ten_pow_next * &ten_pow_next;

        x = (&x_shifted + &a / &x_shifted) / 2;

        ten_pow_current = ten_pow_next;
        current_prec = next_prec;
    }

    if current_prec > prec {
        x = x / UBig::from(BASE_TEN).pow(current_prec - prec);
    }

    x
}

/// Calculates Pi to the specified number of decimal places and returns it as a `String` (e.g., "3.14159...").
///
/// Arguments
/// digits - The number of decimal places to calculate. If `0` is specified, it returns only the integer part `"3"`.
///
/// Returns
/// A String representing the calculated Pi.
///
/// Examples
///
/// use piget::get_pi;
///
/// assert_eq!(get_pi(0), "3");
/// assert_eq!(get_pi(2), "3.14");
/// assert_eq!(get_pi(5), "3.14159");
///
pub fn get_pi(digits: usize) -> String {
    let terms = (digits as f64 / DIGITS_PER_TERM).ceil() as u64;

    let split = if terms > 1 {
        binary_split(0, terms - 1)
    } else {
        SplitResult {
            p: IBig::from(1),
            q: IBig::from(1),
            t: IBig::from(0),
        }
    };

    let s = IBig::from(CHUD_A) * &split.q + &split.t;
    let sqrt_val = sqrt_10005_scaled(digits);
    let sqrt_ibig = IBig::from(sqrt_val);

    let numerator = IBig::from(CHUD_FACTOR) * &sqrt_ibig * &split.q;
    let pi = numerator / s;

    let pi_str = pi.to_string();

    if digits == 0 {
        return "3".to_string();
    }

    let needed_len = digits + 1;
    let truncated = if pi_str.len() > needed_len {
        &pi_str[..needed_len]
    } else {
        &pi_str
    };
    format!("{}.{}", &truncated[..1], &truncated[1..])
}

/// A macro that triggers a compile-time deprecation warning when called without arguments
/// (which calculates the default "3.14").
///
/// # Examples
/// ```
/// use piget::get_pi;
///
/// // Calling with an argument (no warning)
/// let pi_10 = get_pi!(10);
/// ```
#[macro_export]
macro_rules! get_pi {
    () => {{
        #[deprecated(note = "Calculating Pi for default 2 digits (3.14) via piget is inefficient. Consider hardcoding '3.14' directly for better performance.")]
        struct WarnDefaultCall;
        let _ = WarnDefaultCall;
        $crate::get_pi(2)
    }};
    ($digits:expr) => {
        $crate::get_pi($digits)
    };
}
