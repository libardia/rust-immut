use std::ops::Deref;

pub struct Immutable<T> {
    inner: T,
}

impl<T> Deref for Immutable<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T> From<T> for Immutable<T> {
    fn from(inner: T) -> Self {
        Immutable { inner }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inner_simple() {
        let imm = Immutable::from(42);
        assert_eq!(*imm, 42);
    }

    #[test]
    fn test_inner_member() {
        struct Obj {
            pub x: u8,
            pub y: bool,
        }

        impl Obj {
            pub fn test(&self) -> u8 {
                self.x
            }
        }

        let imm = Immutable::from(Obj { x: 5, y: true });
        assert_eq!(imm.x, 5);
        assert_eq!(imm.y, true);
        assert_eq!(imm.test(), 5);
    }
}
