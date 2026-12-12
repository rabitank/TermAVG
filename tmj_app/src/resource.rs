pub mod image;

use std::{
    path::Path, sync::LazyLock ,
};

use tmj_core::{
    resource::{AnyResource, ResourceManager, ResourceMap},
    script::TypeName,
};
use std::cell::UnsafeCell;

pub struct SyncUnsafeCell<T>(UnsafeCell<T>);

unsafe impl<T> Sync for SyncUnsafeCell<T> {}

impl<T> SyncUnsafeCell<T> {
    pub const fn new(value: T) -> Self {
        Self(UnsafeCell::new(value))
    }
    #[inline]
    pub fn get(&self) -> *mut T {
        self.0.get()
    }
}

static RESOURCE: LazyLock<SyncUnsafeCell<ResourceManager>> =
    LazyLock::new(|| SyncUnsafeCell::new(ResourceManager::new()));

pub fn get<'a, T>(path: impl AsRef<Path>) -> &'a mut T
where
    T: AnyResource + TypeName,
{
    let mgr = unsafe {
        &mut *RESOURCE.get()
    };
    mgr.get_res_mut::<T>(&path.as_ref().to_str().unwrap().into()).unwrap()
}

