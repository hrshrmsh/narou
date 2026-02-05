#[macro_export]
macro_rules! cascade_from_unsigned {
    ($enum_type:ty) => {
        impl From<u8> for $enum_type {
            fn from(value: u8) -> Self {
                (value as u64).into()
            }
        }

        impl From<u16> for $enum_type {
            fn from(value: u16) -> Self {
                (value as u64).into()
            }
        }

        impl From<u32> for $enum_type {
            fn from(value: u32) -> Self {
                (value as u64).into()
            }
        }

        impl From<usize> for $enum_type {
            fn from(value: usize) -> Self {
                (value as u64).into()
            }
        }
    };
}

#[macro_export]
macro_rules! cascade_tryfrom_unsigned {
    ($enum_type:ty) => {
        impl TryFrom<u8> for $enum_type {
            type Error = NarouError;

            fn try_from(value: u8) -> Result<Self, Self::Error> {
                Self::try_from(value as u64)
            }
        }

        impl TryFrom<u16> for $enum_type {
            type Error = NarouError;

            fn try_from(value: u16) -> Result<Self, Self::Error> {
                Self::try_from(value as u64)
            }
        }

        impl TryFrom<u32> for $enum_type {
            type Error = NarouError;

            fn try_from(value: u32) -> Result<Self, Self::Error> {
                Self::try_from(value as u64)
            }
        }

        impl TryFrom<usize> for $enum_type {
            type Error = NarouError;

            fn try_from(value: usize) -> Result<Self, Self::Error> {
                Self::try_from(value as u64)
            }
        }
    };
}

#[macro_export]
macro_rules! cascade_tryfrom_signed {
    ($enum_type:ty) => {
        impl TryFrom<i8> for $enum_type {
            type Error = NarouError;

            fn try_from(value: i8) -> Result<Self, Self::Error> {
                Self::try_from(value as i64)
            }
        }

        impl TryFrom<i16> for $enum_type {
            type Error = NarouError;

            fn try_from(value: i16) -> Result<Self, Self::Error> {
                Self::try_from(value as i64)
            }
        }

        impl TryFrom<i32> for $enum_type {
            type Error = NarouError;

            fn try_from(value: i32) -> Result<Self, Self::Error> {
                Self::try_from(value as i64)
            }
        }

        impl TryFrom<isize> for $enum_type {
            type Error = NarouError;

            fn try_from(value: isize) -> Result<Self, Self::Error> {
                Self::try_from(value as i64)
            }
        }
    };
}

pub use cascade_from_unsigned;
pub use cascade_tryfrom_signed;
pub use cascade_tryfrom_unsigned;
