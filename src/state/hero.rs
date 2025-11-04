use std::collections::HashMap;

use bincode::{Decode, Encode};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Encode, Decode, Debug)]
pub struct Hero {
    /// Keys are file/directory paths, values are file/directory names.
    pub inventory_items: HashMap<String, String>,
}
