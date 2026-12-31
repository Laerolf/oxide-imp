pub struct PollAttempt<T> {
    /// All elements fetched in the [`PollAttempt`].
    pub all: Vec<T>,
    /// All new elements fetched in the [`PollAttempt`].
    pub new: Vec<T>,
}
