use crate::{
    display::{self, Display},
    error::Result,
};

#[tauri::command]
pub fn list_displays() -> Result<Vec<Display>> {
    display::list()
}
