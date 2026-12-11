#[derive(Debug, PartialEq, Eq)]
pub enum Visibility {
    Hidden,
    Shown,
}

impl Visibility {
    pub fn toggled(self) -> Self {
        match self {
            Self::Hidden => Self::Shown,
            Self::Shown => Self::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_toggles_in_both_directions() {
        assert_eq!(Visibility::Shown.toggled(), Visibility::Hidden);
        assert_eq!(Visibility::Hidden.toggled(), Visibility::Shown);
    }
}
