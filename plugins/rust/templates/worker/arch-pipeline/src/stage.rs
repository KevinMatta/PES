//! A stage turns one input into one output or rejects it. Stages compose with `then`.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{stage}: {reason}")]
pub struct StageError {
    pub stage: &'static str,
    pub reason: String,
}

impl StageError {
    pub fn new(stage: &'static str, reason: impl Into<String>) -> Self {
        Self {
            stage,
            reason: reason.into(),
        }
    }
}

pub trait Stage {
    type In;
    type Out;

    /// Transforms one item.
    ///
    /// # Errors
    /// Returns a `StageError` when the item must be rejected.
    fn apply(&self, input: Self::In) -> Result<Self::Out, StageError>;

    /// Runs `next` on the output of this stage.
    fn then<Next>(self, next: Next) -> Then<Self, Next>
    where
        Self: Sized,
        Next: Stage<In = Self::Out>,
    {
        Then {
            first: self,
            second: next,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Then<First, Second> {
    first: First,
    second: Second,
}

impl<First, Second> Stage for Then<First, Second>
where
    First: Stage,
    Second: Stage<In = First::Out>,
{
    type In = First::In;
    type Out = Second::Out;

    fn apply(&self, input: Self::In) -> Result<Self::Out, StageError> {
        let middle = self.first.apply(input)?;
        self.second.apply(middle)
    }
}

/// An item that a stage rejected. `position` is the 1-based number of the item in the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub position: usize,
    pub error: StageError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome<T> {
    pub accepted: Vec<T>,
    pub rejected: Vec<Rejection>,
}

/// Runs `stage` over every input. Bad items are collected, never silently dropped.
pub fn run<S: Stage>(stage: &S, inputs: impl IntoIterator<Item = S::In>) -> Outcome<S::Out> {
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    for (index, input) in inputs.into_iter().enumerate() {
        match stage.apply(input) {
            Ok(output) => accepted.push(output),
            Err(error) => rejected.push(Rejection {
                position: index + 1,
                error,
            }),
        }
    }
    Outcome { accepted, rejected }
}
