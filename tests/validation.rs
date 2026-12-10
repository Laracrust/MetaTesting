//! Tests of the `rule()` tester against a rule that accepts even numbers.

mod common;

use common::{EvenRule, RequiredRule};
use laracrust_meta_testing::rule;

#[laravel::test(app = common::create)]
async fn passes_a_value_the_rule_accepts() {
    rule(EvenRule).assert_passes(4).await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "but it failed with")]
async fn passes_panics_for_a_value_the_rule_rejects() {
    rule(EvenRule).assert_passes(3).await;
}

#[laravel::test(app = common::create)]
async fn fails_a_value_the_rule_rejects() {
    rule(EvenRule).assert_fails(3).await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "but it passed")]
async fn fails_panics_for_a_value_the_rule_accepts() {
    rule(EvenRule).assert_fails(4).await;
}

#[laravel::test(app = common::create)]
async fn fails_with_the_rule_message() {
    rule(EvenRule).assert_fails_with(3, "Must be even.").await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "but its messages are")]
async fn fails_with_panics_for_another_message() {
    rule(EvenRule).assert_fails_with(3, "Other.").await;
}

#[laravel::test(app = common::create)]
async fn skips_a_missing_field() {
    rule(EvenRule).assert_skips_missing().await;
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "rule skips a missing field")]
async fn skips_missing_panics_for_an_implicit_rule() {
    rule(RequiredRule).assert_skips_missing().await;
}
