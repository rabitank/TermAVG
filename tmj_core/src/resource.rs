use anyhow::Context;

use crate::script::TypeName;
use std::{
    any::{Any, TypeId},
    collections::HashMap,
    path::Path,
};

pub trait ResItem {
    fn load_from(path: impl AsRef<Path>) -> anyhow::Result<Self>
    where
        Self: Sized;
    fn release_data(&mut self);
    fn dynamic(&self) -> bool;
    fn is_res_valid(&self) -> bool;
    fn is_dynamic_load(&self) -> bool {
        false
    }
}

pub trait AnyResource: Any + Send + Sync + ResItem {}

pub trait ResourceMap {
    fn get_res<T>(&mut self, path: &String) -> anyhow::Result<&T>
    where
        T: AnyResource + TypeName;
    fn get_res_mut<T>(&mut self, ve_name: &String) -> anyhow::Result<&mut T>
    where
        T: AnyResource + TypeName;
    fn reload<T>(&mut self) -> anyhow::Result<&mut T>
    where
        T: AnyResource + TypeName;
}

pub struct ResourceManager {
    resources: HashMap<String, Box<dyn AnyResource>>,
}
impl ResourceManager {
    pub fn new() -> Self {
        ResourceManager {
            resources: HashMap::default(),
        }
    }
}

impl ResourceMap for ResourceManager {
    fn get_res<T>(&mut self, path: &String) -> anyhow::Result<&T>
    where
        T: AnyResource + TypeName,
    {
        if !self.resources.contains_key(path) {
            let new_res =
                T::load_from(path).context(format!("{path} load failed, is not valid resouce."))?;
            if !new_res.is_res_valid() {
                return Err(anyhow::anyhow!("{path} load failed, is not valid resouce."));
            }
            // lost new_res
            self.resources.insert(path.clone(), Box::new(new_res));
        }

        let r = self.resources[path].as_ref() as &dyn Any;
        return r
            .downcast_ref::<T>()
            .ok_or(anyhow::anyhow!("{path} resource is not a {}", T::TYPE_NAME));
    }

    fn get_res_mut<'a, T>(&'a mut self, path: &String) -> anyhow::Result<&'a mut T>
    where
        T: AnyResource + TypeName,
    {
        if !self.resources.contains_key(path) {
            let new_res =
                T::load_from(path).context(format!("{path} load failed, is not valid resouce."))?;
            if !new_res.is_res_valid() {
                return Err(anyhow::anyhow!("{path} load failed, is not valid resouce."));
            }
            // lost new_res
            self.resources.insert(path.clone(), Box::new(new_res));
        }

        let r: &mut dyn Any = &mut **self.resources.get_mut(path).unwrap();
        r.downcast_mut::<T>()
            .ok_or(anyhow::anyhow!("{path} resource is not a {}", T::TYPE_NAME))
    }

    fn reload<T>(&mut self) -> anyhow::Result<&mut T>
    where
        T: AnyResource + TypeName,
    {
        todo!()
    }
}
