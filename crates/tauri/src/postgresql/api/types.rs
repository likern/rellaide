use std::collections::HashMap;

use crate::postgresql::{ClusterID, DatabasePool};

pub type DatabaseName = String;
pub type Key = (ClusterID, DatabaseName);
pub type HashMapPool = HashMap<Key, DatabasePool>;
