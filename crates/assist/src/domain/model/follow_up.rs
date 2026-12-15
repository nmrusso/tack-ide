/// A retry with a follow-up: the instruction and answer of the attempt it refines (the new
/// instruction says what to change).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowUp {
    pub previous_instruction: String,
    pub previous_answer: String,
}
