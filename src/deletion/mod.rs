mod staged;
mod unstaged;
mod with_modification;
mod with_untracked;

pub(crate) use staged::prepare as prepare_staged;
pub(crate) use unstaged::prepare as prepare_unstaged;
pub(crate) use with_modification::prepare as prepare_with_modification;
pub(crate) use with_untracked::prepare as prepare_with_untracked;
