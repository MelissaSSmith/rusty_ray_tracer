use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEST_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn create() -> Self {
        let id = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("cli_render_test_{}_{}", std::process::id(), id));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn has_visible_pixel(path: &PathBuf) -> bool {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(3)
        .flat_map(str::split_whitespace)
        .filter_map(|channel| channel.parse::<u16>().ok())
        .any(|channel| channel > 0)
}

#[test]
fn create_object_writes_a_visible_render_to_the_requested_output() {
    let directory = TestDirectory::create();
    let obj_path = directory.path().join("triangle.obj");
    let output_path = directory.path().join("render.ppm");
    fs::write(
        &obj_path,
        "v -0.5 -0.5 0\nv 0.5 -0.5 0\nv 0 0.5 0\nf 1 3 2\n",
    )
    .unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_rusty_ray_tracer"))
        .current_dir(directory.path())
        .args([
            "create_object",
            obj_path.to_str().unwrap(),
            output_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        has_visible_pixel(&output_path),
        "rendered output is completely black"
    );
}

#[test]
fn convert_png_to_obj_preserves_the_source_and_writes_render_outputs() {
    let directory = TestDirectory::create();
    let source_path = directory.path().join("source.png");
    let obj_path = directory.path().join("converted.obj");
    let output_path = directory.path().join("rendered.png");
    let ppm_path = directory.path().join("rendered.ppm");
    let source_image = include_bytes!("../capsule_test.png");
    fs::write(&source_path, source_image).unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_rusty_ray_tracer"))
        .current_dir(directory.path())
        .args([
            "convert_png_to_obj",
            source_path.to_str().unwrap(),
            obj_path.to_str().unwrap(),
            output_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read(&source_path).unwrap(), source_image);
    let obj = fs::read_to_string(&obj_path).unwrap();
    assert!(
        obj.lines().any(|line| line.starts_with("v ")),
        "converted OBJ has no vertex records"
    );
    assert!(
        has_visible_pixel(&ppm_path),
        "rendered output is completely black"
    );
    assert!(fs::metadata(&output_path).unwrap().len() > 0);
}
