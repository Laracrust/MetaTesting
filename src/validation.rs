//! Tests of one validation rule without an HTTP request.

use laravel::validation::{Rule, Rules, ValidationError, ValidationRule};
use serde_json::{Map, Value};

/// The name of the field that holds the value under test.
const FIELD: &str = "value";

/// Starts a test of one validation rule without an HTTP request.
///
/// The rule runs through the framework's own `Rules::validate`, so it sees the value as it would
/// in a request. Call this inside a `#[laravel::test]` when the rule resolves services.
///
/// ```no_run
/// # use laracrust_meta_testing::rule;
/// # async fn test(my_rule: impl laravel::validation::ValidationRule + 'static) {
/// rule(my_rule)
///     .assert_passes(2)
///     .await;
/// # }
/// ```
pub fn rule<R: ValidationRule + 'static>(rule: R) -> PendingRule {
    PendingRule {
        rules: Rules::new().field(FIELD, [Rule::custom(rule)]),
    }
}

/// A validation rule waiting for the value to test.
pub struct PendingRule {
    rules: Rules,
}

impl PendingRule {
    /// Asserts that the rule accepts the value.
    ///
    /// # Panics
    ///
    /// Panics with the rule's messages when the value fails, or with the error when the rule
    /// cannot run.
    pub async fn assert_passes(&self, value: impl Into<Value>) {
        let value = value.into();
        match self.run(Some(value.clone())).await {
            Ok(()) => {}
            Err(ValidationError::Invalid(errors)) => panic!(
                "Failed asserting that the rule accepts {value}, but it failed with: {:?}",
                errors.errors()
            ),
            Err(ValidationError::Failed(error)) => {
                panic!(
                    "Failed asserting that the rule accepts {value}, but it could not run: {error}"
                )
            }
        }
    }

    /// Asserts that the rule rejects the value.
    ///
    /// # Panics
    ///
    /// Panics when the rule accepts the value or cannot run.
    pub async fn assert_fails(&self, value: impl Into<Value>) {
        self.failure_messages(value.into()).await;
    }

    /// Asserts that the rule rejects the value with this exact message.
    ///
    /// # Panics
    ///
    /// Panics when the rule accepts the value, cannot run, or fails with other messages, which
    /// the panic message lists.
    pub async fn assert_fails_with(&self, value: impl Into<Value>, message: &str) {
        let value = value.into();
        let messages = self.failure_messages(value.clone()).await;
        assert!(
            messages.iter().any(|actual| actual == message),
            "Failed asserting that the rule rejects {value} with `{message}`, but its messages are: {messages:?}"
        );
    }

    /// Asserts that the rule accepts an input where the field is absent.
    ///
    /// A rule that is not implicit does not run for a missing field. An implicit rule runs and
    /// may reject it, which fails this assertion.
    ///
    /// # Panics
    ///
    /// Panics when the rule rejects the missing field or cannot run.
    pub async fn assert_skips_missing(&self) {
        match self.run(None).await {
            Ok(()) => {}
            Err(error) => panic!(
                "Failed asserting that the rule skips a missing field, but it failed: {error}"
            ),
        }
    }

    /// Validates the value, or an empty input when there is none.
    async fn run(&self, value: Option<Value>) -> Result<(), ValidationError> {
        let mut input = Map::new();
        if let Some(value) = value {
            input.insert(FIELD.to_owned(), value);
        }

        self.rules.validate(&input).await
    }

    /// Returns the messages of a failed validation, and panics when the value passes.
    async fn failure_messages(&self, value: Value) -> Vec<String> {
        match self.run(Some(value.clone())).await {
            Ok(()) => panic!("Failed asserting that the rule rejects {value}, but it passed."),
            Err(ValidationError::Invalid(errors)) => {
                errors.errors().get(FIELD).cloned().unwrap_or_default()
            }
            Err(ValidationError::Failed(error)) => {
                panic!(
                    "Failed asserting that the rule rejects {value}, but it could not run: {error}"
                )
            }
        }
    }
}
