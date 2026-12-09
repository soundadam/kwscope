//! 导入过的 bundle 留一份：`<数据目录>/kwscope/bundles/stage_one`、`stage_two`，下次启动自动载入。
//!
//! 导入成功（两级接得上）才复制；再导一次同一级就整份换掉，侧栏 ✖ 卸下时一并删掉。
//! 拷进来的是 bundle 所在目录，跳过隐藏项和里面另一个 bundle 的子目录，所以整个导出目录
//! 拖进来时一级、二级各存各的。

use anyhow::{Context, Result};
use kwscope::kws::adapter::ADAPTERS;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    One,
    Two,
}

impl Stage {
    fn dir(self) -> &'static str {
        match self {
            Stage::One => "stage_one",
            Stage::Two => "stage_two",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// macOS `~/Library/Application Support/<name>/bundles`，Linux `~/.local/share/…`，
    /// Windows `%APPDATA%\…`。
    pub fn for_app(name: &str) -> Option<Self> {
        dirs::data_dir().map(|d| Self::at(d.join(name).join("bundles")))
    }

    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn slot(&self, stage: Stage) -> PathBuf {
        self.root.join(stage.dir())
    }

    /// 库里有没有存着的 bundle；有就把 [`Self::root`] 整个导入。
    pub fn has_any(&self) -> bool {
        [Stage::One, Stage::Two]
            .into_iter()
            .any(|s| self.slot(s).is_dir())
    }

    /// 把 `from` 这个 bundle 目录存成这一级，换掉原来的。`from` 本来就是库里那份时不动。
    pub fn store(&self, stage: Stage, from: &Path) -> Result<()> {
        let slot = self.slot(stage);
        if same_dir(from, &slot) {
            return Ok(());
        }
        std::fs::create_dir_all(&self.root)
            .with_context(|| format!("create {}", self.root.display()))?;
        // 先拷到旁边的隐藏目录，拷完再换上，拷到一半失败时原来那份还在
        let fresh = self.root.join(format!(".{}.new", stage.dir()));
        if fresh.exists() {
            std::fs::remove_dir_all(&fresh)?;
        }
        copy_bundle(from, &fresh, true)
            .with_context(|| format!("copy {} to {}", from.display(), fresh.display()))?;
        if slot.exists() {
            std::fs::remove_dir_all(&slot).with_context(|| format!("remove {}", slot.display()))?;
        }
        std::fs::rename(&fresh, &slot).with_context(|| format!("move into {}", slot.display()))
    }

    pub fn remove(&self, stage: Stage) -> Result<()> {
        let slot = self.slot(stage);
        if slot.exists() {
            std::fs::remove_dir_all(&slot).with_context(|| format!("remove {}", slot.display()))?;
        }
        Ok(())
    }
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// 拷 `from` 下的文件；`top` 之下的子目录若自己是个 bundle（有认得的 json）就跳过。
fn copy_bundle(from: &Path, to: &Path, top: bool) -> Result<()> {
    if !top && ADAPTERS.iter().any(|a| from.join(a.meta_file).is_file()) {
        return Ok(());
    }
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            copy_bundle(&path, &to.join(&name), false)?;
        } else if path.is_file() {
            std::fs::copy(&path, to.join(&name))
                .with_context(|| format!("copy {}", path.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// 每个测试自己的空目录。
    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kwscope-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn store_copies_the_bundle_without_a_nested_one_and_replaces_the_old() {
        let dir = scratch("store");
        let export = dir.join("export");
        write(&export.join("stage_one.json"), "{}");
        write(&export.join("stage_one.onnx"), "one");
        write(&export.join("extra/notes.txt"), "kept");
        write(&export.join(".DS_Store"), "");
        write(&export.join("stage_two/stage_two.json"), "{}");
        let lib = Library::at(dir.join("lib"));
        assert!(!lib.has_any());

        write(&lib.slot(Stage::One).join("old.onnx"), "old");
        lib.store(Stage::One, &export).unwrap();
        let slot = lib.slot(Stage::One);
        assert_eq!(names(&slot), ["extra", "stage_one.json", "stage_one.onnx"]);
        assert_eq!(names(&slot.join("extra")), ["notes.txt"]);
        assert!(lib.has_any());
        assert_eq!(names(lib.root()), ["stage_one"]);

        // 从库里那份再导一次：不动
        lib.store(Stage::One, &slot).unwrap();
        assert_eq!(names(&slot), ["extra", "stage_one.json", "stage_one.onnx"]);

        lib.remove(Stage::One).unwrap();
        lib.remove(Stage::Two).unwrap();
        assert!(!lib.has_any());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
