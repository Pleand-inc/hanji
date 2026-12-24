mod clusters;
mod facts;
mod tables;
mod widths;

pub(crate) use clusters::cells_of_one_that_no_other_joins;
pub use clusters::joins;
pub(crate) use widths::cells_set_by;
pub use widths::{cells_alone, cells_of, is_dropped_alone, takes_a_selector};
