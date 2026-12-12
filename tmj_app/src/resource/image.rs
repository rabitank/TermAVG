use std::{fs::File, path::Path};

use anyhow::Context;
use image::{DynamicImage, ImageReader};
use tmj_core::{resource::{AnyResource, ResItem}, script::TypeName};

#[derive(Debug, TypeName)]
pub struct ResDynamicImage {
    dynamic_image: DynamicImage
}
impl ResDynamicImage {
    pub fn get_data(&mut self) -> &mut DynamicImage{
        return &mut self.dynamic_image;
    }
}
impl ResItem for ResDynamicImage {
    fn load_from(path: impl AsRef<Path>) -> anyhow::Result<Self>
    where
        Self: Sized,
    {
        let file = File::open(&path).context(format!(
            "open {:?} field!",
            path.as_ref().to_path_buf().as_mut_os_string()
        ))?;
        let reader = std::io::BufReader::new(file);
        // 2. 创建 ImageReader 并解码
        // 如果不确定格式，可以使用 with_guessed_format
        // 或者直接通过扩展名自动识别： ImageReader::open("example.png")?
        let mut image_reader = ImageReader::new(reader);
        image_reader.set_format(image::ImageFormat::Png); // 明确指定格式
        Ok(ResDynamicImage {
            dynamic_image: image_reader.decode()?
        })
    }

    fn release_data(&mut self) {
        // 不释放
    }

    fn dynamic(&self) -> bool {
        // 动态动态还没做
        return false;
    }

    fn is_res_valid(&self) -> bool {
        // 不检查
        return true;
    }
}
impl AnyResource for ResDynamicImage{}
