
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use crate::model::URL;


// { "abc123": URL { link: https://link.to } }
pub type UrlState = Arc<RwLock<HashMap<String, URL>>>;