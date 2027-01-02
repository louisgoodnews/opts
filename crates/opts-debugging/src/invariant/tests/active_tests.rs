//! Unit tests `active_tests` of the parent module.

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
