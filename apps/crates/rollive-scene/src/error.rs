#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SceneError {
    #[error("scene not found")]
    SceneNotFound,
    #[error("source not found")]
    SourceNotFound,
    #[error("filter not found")]
    FilterNotFound,
    #[error("scene item not found")]
    ItemNotFound,
    #[error("index out of range")]
    IndexOutOfRange,
    #[error("a setup needs at least one scene")]
    LastScene,
    #[error("a scene cannot contain itself")]
    Cycle,
    #[error("a group can be in a scene only once")]
    GroupAlreadyInScene,
    #[error("groups cannot hold groups")]
    NestedGroup,
    #[error("the item is not a group")]
    NotAGroup,
    #[error("a group needs at least one item")]
    EmptyGroup,
    #[error("the setup has no vertical canvas")]
    NoVertical,
    #[error("the setup already has a vertical canvas")]
    VerticalExists,
}

pub type Result<T> = std::result::Result<T, SceneError>;
