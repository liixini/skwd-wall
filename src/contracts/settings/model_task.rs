#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelWork {
    Import,
    Delete,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ModelTask {
    #[default]
    Idle,
    Running(ModelWork),
    Done(String),
    Failed(ModelWork, String),
}

impl ModelTask {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running(_))
    }
}
