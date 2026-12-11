//! Invariant macros: checks that run in debug builds and compile to nothing in release builds.
//!
//! A check runs when the calling crate is built with `debug_assertions` on, or when the
//! `invariants` feature of this crate is enabled. Otherwise the macro expands to an `if` whose
//! guard is false at run time: the condition and the operands are never evaluated.
//! A failed check panics with the condition text, the message and the `file:line` of the call.

/// Checks that `$cond` holds; panics with the condition, the message and the location if not.
///
/// The message is a format string with the same syntax as [`format_args!`], so inline
/// captures such as `"got {x}"` work.
///
/// # Panics
///
/// Panics when the check is active and `$cond` is `false`.
///
/// # Examples
///
/// ```
/// let lanes = 3;
/// opts_debugging::invariant!(lanes > 0, "a road has at least one lane, got {lanes}");
/// ```
#[macro_export]
macro_rules! invariant {
    ($cond:expr, $($arg:tt)+) => {
        if (::core::cfg!(debug_assertions) || $crate::INVARIANTS_FEATURE) && !($cond) {
            ::core::panic!(
                "invariant failed: `{}` does not hold at {}:{}: {}",
                ::core::stringify!($cond),
                ::core::file!(),
                ::core::line!(),
                ::core::format_args!($($arg)+)
            );
        }
    };
}

/// Checks that two values are equal; panics with both values, the message and the location if not.
///
/// The operands are compared with `==` and printed with `{:?}`, so both need `PartialEq` and `Debug`.
///
/// # Panics
///
/// Panics when the check is active and the values differ.
///
/// # Examples
///
/// ```
/// opts_debugging::invariant_eq!(1 + 1, 2, "arithmetic is broken");
/// ```
#[macro_export]
macro_rules! invariant_eq {
    ($left:expr, $right:expr, $($arg:tt)+) => {
        if ::core::cfg!(debug_assertions) || $crate::INVARIANTS_FEATURE {
            match (&$left, &$right) {
                (left_val, right_val) => {
                    if !(*left_val == *right_val) {
                        ::core::panic!(
                            "invariant failed: `{} == {}` does not hold at {}:{}: left: {:?}, right: {:?}: {}",
                            ::core::stringify!($left),
                            ::core::stringify!($right),
                            ::core::file!(),
                            ::core::line!(),
                            left_val,
                            right_val,
                            ::core::format_args!($($arg)+)
                        );
                    }
                }
            }
        }
    };
    ($left:expr, $right:expr $(,)?) => {
        $crate::invariant_eq!($left, $right, "values are equal")
    };
}

/// Checks that two values differ; panics with both values, the message and the location if equal.
///
/// The operands need `PartialEq` and `Debug`, as for [`invariant_eq!`].
///
/// # Panics
///
/// Panics when the check is active and the values are equal.
///
/// # Examples
///
/// ```
/// opts_debugging::invariant_ne!(1, 2, "two lanes must not share an id");
/// ```
#[macro_export]
macro_rules! invariant_ne {
    ($left:expr, $right:expr, $($arg:tt)+) => {
        if ::core::cfg!(debug_assertions) || $crate::INVARIANTS_FEATURE {
            match (&$left, &$right) {
                (left_val, right_val) => {
                    if *left_val == *right_val {
                        ::core::panic!(
                            "invariant failed: `{} != {}` does not hold at {}:{}: both are {:?}: {}",
                            ::core::stringify!($left),
                            ::core::stringify!($right),
                            ::core::file!(),
                            ::core::line!(),
                            left_val,
                            ::core::format_args!($($arg)+)
                        );
                    }
                }
            }
        }
    };
    ($left:expr, $right:expr $(,)?) => {
        $crate::invariant_ne!($left, $right, "values differ")
    };
}

#[cfg(any(debug_assertions, feature = "invariants"))]
#[cfg(test)]
mod active_tests {
    #[test]
    fn a_passing_invariant_does_nothing() {
        crate::invariant!(2 > 1, "two is greater than one");
        crate::invariant_eq!(1 + 1, 2, "arithmetic");
        crate::invariant_ne!(1, 2, "distinct");
    }

    #[test]
    #[should_panic(expected = "invariant failed: `count > 0` does not hold")]
    fn a_failing_invariant_names_the_condition() {
        let count = 0;
        crate::invariant!(count > 0, "need a vehicle");
    }

    #[test]
    #[should_panic(expected = "got 0 lanes")]
    fn the_message_takes_inline_arguments() {
        let lanes = 0;
        crate::invariant!(lanes > 0, "got {lanes} lanes");
    }

    #[test]
    #[should_panic(expected = "left: 1, right: 2: ids match")]
    fn a_failing_eq_prints_both_values() {
        crate::invariant_eq!(1, 2, "ids match");
    }

    #[test]
    #[should_panic(expected = "both are 3: ids differ")]
    fn a_failing_ne_prints_the_shared_value() {
        crate::invariant_ne!(3, 3, "ids differ");
    }

    #[test]
    #[should_panic(expected = "at ")]
    fn a_failure_reports_file_and_line() {
        crate::invariant!(false, "always fails");
    }
}

#[cfg(all(not(debug_assertions), not(feature = "invariants")))]
#[cfg(test)]
mod inactive_tests {
    use std::cell::Cell;

    /// Runs only in a release build without the feature: `cargo test --release -p opts-debugging`.
    #[test]
    fn a_disabled_invariant_neither_evaluates_nor_panics() {
        let evaluated = Cell::new(false);
        let touch = || {
            evaluated.set(true);
            false
        };
        crate::invariant!(touch(), "never checked");
        crate::invariant_eq!(touch(), true, "never checked");
        crate::invariant_ne!(touch(), false, "never checked");
        assert!(
            !evaluated.get(),
            "a disabled invariant evaluated its operands"
        );
    }
}
