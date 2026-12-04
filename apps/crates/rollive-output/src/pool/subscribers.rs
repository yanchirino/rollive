use std::sync::{Arc, Mutex};

use super::subscriber::Subscriber;

pub type Subscribers = Arc<Mutex<Vec<Subscriber>>>;
