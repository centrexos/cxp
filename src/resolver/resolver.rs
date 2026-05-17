use crate::backend::{
    apt::AptBackend,
    dnf::DnfBackend,
    traits::Backend,
};

pub fn get_backend() -> Box<dyn Backend> {
    if std::path::Path::new("/usr/bin/apt").exists() {
        Box::new(AptBackend)
    } else {
        Box::new(DnfBackend)
    }
}