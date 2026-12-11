#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Conditional {
    LessThan(i64),
    GreaterThan(i64),
    Unconditional,
}

impl Conditional {
    pub fn get_condition(&self) -> Box<dyn Fn(i64) -> bool + '_> {
        match self {
            Self::Unconditional => Box::new(|_| true),
            Self::LessThan(lt) => Box::new(move |x| x < *lt),
            Self::GreaterThan(gt) => Box::new(move |x| x > *gt),
        }
    }

    pub fn evaluate_against(&self, x: i64) -> bool {
        match self {
            Self::Unconditional => true,
            Self::LessThan(lt) => x < *lt,
            Self::GreaterThan(gt) => x > *gt,
        }
    }
}
