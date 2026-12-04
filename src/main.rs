use crate::draw::obj_format::OBJParser;
use crate::features::camera::Camera;
use crate::features::shapes::group::Group;
use crate::features::shapes::shape::Shape;
use crate::world_builder::create_default_world_with_group;
use canvas_draw::obj_format::OBJFormat;
use canvas_draw::png_format::PNGFile;
use canvas_draw::ppm_format::PPMFile;
use core::f64::consts::PI;
use std::env;
use std::fs;
use std::time::Instant;

mod draw;
mod features;
mod world_builder;

const RENDER_SIZE: i32 = 300;
const FIELD_OF_VIEW: f64 = PI / 2.0;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let start = Instant::now();
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).ok_or_else(|| {
        String::from("Usage: rusty_ray_tracer <create_object|convert_png_to_obj> <input> <output> [final_output]")
    })?;
    let filename = args
        .get(2)
        .ok_or_else(|| String::from("Missing input filename"))?;

    println!("Started {} {}", command, filename);

    match command.as_str() {
        "create_object" => {
            let output_file = args.get(3).ok_or_else(|| {
                String::from("Usage: rusty_ray_tracer create_object <input.obj> <output.ppm>")
            })?;
            let group = OBJParser::parse(filename);
            println!("Parsed into group. Time {}", start.elapsed().as_secs());

            let camera =
                Camera::fit_to_bounds(group.bounds(), RENDER_SIZE, RENDER_SIZE, FIELD_OF_VIEW)?;
            let world = create_default_world_with_group(group);
            println!("Created World. Time {}", start.elapsed().as_secs());

            let canvas = camera.render(world);
            println!("Rendered World. Time {}", start.elapsed().as_secs());
            canvas.convert_to_ppm_and_save(output_file.clone());
        }
        "convert_png_to_obj" => {
            let output_file = args.get(3).ok_or_else(|| {
                String::from("Usage: rusty_ray_tracer convert_png_to_obj <input.png> <output.obj> <output.png>")
            })?;
            let final_file = args.get(4).ok_or_else(|| {
                String::from("Usage: rusty_ray_tracer convert_png_to_obj <input.png> <output.obj> <output.png>")
            })?;

            let empty_world =
                create_default_world_with_group(Shape::Group(Group::create()).create());
            let extraction_canvas =
                Camera::create(RENDER_SIZE, RENDER_SIZE, FIELD_OF_VIEW).render(empty_world);
            extraction_canvas.convert_png_to_obj(filename.clone(), output_file.clone(), 0.2);
            normalize_obj_vertices(output_file)?;

            let group = OBJParser::parse(output_file);
            let camera =
                Camera::fit_to_bounds(group.bounds(), RENDER_SIZE, RENDER_SIZE, FIELD_OF_VIEW)?;
            let world = create_default_world_with_group(group);
            println!("Created World. Time {}", start.elapsed().as_secs());

            let canvas = camera.render(world);
            println!("Rendered World. Time {}", start.elapsed().as_secs());
            let ppm_path = std::path::PathBuf::from(final_file).with_extension("ppm");
            let ppm_path = ppm_path.to_string_lossy().into_owned();
            canvas.convert_to_ppm_and_save(ppm_path.clone());
            canvas
                .convert_to_png_and_save(ppm_path, final_file.clone())
                .map_err(|error| error.to_string())?;
        }
        _ => {
            return Err(format!("Unknown command: {command}"));
        }
    }

    println!(
        "Finished {} {}. Final Time {}",
        command,
        filename,
        start.elapsed().as_secs()
    );
    Ok(())
}

fn normalize_obj_vertices(filename: &str) -> Result<(), String> {
    let contents = fs::read_to_string(filename).map_err(|error| error.to_string())?;
    let normalized = contents
        .lines()
        .map(|line| {
            let coordinates: Vec<&str> = line.split_whitespace().collect();
            if coordinates.len() == 3
                && coordinates.iter().all(|value| value.parse::<f64>().is_ok())
            {
                format!("v {}", line.trim())
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<String>>()
        .join("\n");
    fs::write(filename, normalized).map_err(|error| error.to_string())
}
