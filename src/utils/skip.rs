use crate::enums::{DateRange, IntRange, LibType, UpdateType};

pub fn update_type(ut: &Option<UpdateType>) -> bool {
    match ut {
        Some(u) => match u {
            UpdateType::GeneralLastUp => false,
            _ => true,
        },
        None => true,
    }
}

pub fn libtype(lt: &Option<LibType>) -> bool {
    match lt {
        Some(l) => match l {
            LibType::New => false,
            _ => true,
        },
        None => true,
    }
}

pub fn boolnum(bn: &Option<bool>) -> bool {
    match bn {
        Some(b) => *b,
        None => false,
    }
}

pub fn date_range(dr: &Option<DateRange>) -> bool {
    match dr {
        Some(d) => d.is_none(),
        None => true,
    }
}

pub fn int_range(ir: &Option<IntRange>) -> bool {
    match ir {
        Some(i) => i.is_none(),
        None => true,
    }
}
