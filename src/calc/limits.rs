//! Go `calc/limits.go`: limits for the functions that build arrays.
//!
//! Without them a size such as 1e9 makes Go allocate until the process
//! dies. Rows and columns are an Excel worksheet's; the cell cap keeps the
//! largest result to 128 MiB of `f64`.

/// Rows in an Excel worksheet.
pub(super) const MAX_ROWS: f64 = 1_048_576.0;
/// Columns in an Excel worksheet.
pub(super) const MAX_COLUMNS: f64 = 16_384.0;
/// Cells in one result (4096 × 4096).
pub(super) const MAX_CELLS: f64 = 16_777_216.0;
