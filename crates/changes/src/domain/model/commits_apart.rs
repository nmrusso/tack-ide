/// How many commits two branches have that the other one lacks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommitsApart {
    pub only_left: u32,
    pub only_right: u32,
}
