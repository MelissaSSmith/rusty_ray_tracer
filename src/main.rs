use canvas_draw::ppm_format::PPMFile;
use core::f64::consts::PI;
use linear_algebra::matrix::Matrix;
use linear_algebra::point::Point;
use linear_algebra::tuple_trait::Tuple;
use linear_algebra::vector::Vector;
use std::env;
use std::path::PathBuf;
use std::time::Instant;
use canvas_draw::obj_format::OBJFormat;
use canvas_draw::png_format::PNGFile;
use crate::draw::obj_format::OBJParser;
use crate::features::camera::Camera;
use crate::features::shapes::shape::Shape;
use crate::features::shapes::shape::Shape::Group;
use crate::world_builder::create_default_world_with_group;

mod features;
mod draw;
mod world_builder;


// Command 1: generate image from obj file using a default world `create_object <filename>`

fn main() {
    let start = Instant::now();
    let args: Vec<String> = env::args().collect();

    let command = &args[1];
    let filename = &args[2];
    let output_file = &args[3];
    let final_file = &args[4];

    println!("Started {} {}", command, filename);

    let camera = Camera::create(300, 300, PI/2.0) //high def: 1080 1080
        .with_transform(Matrix::view_transform(
            Point::create(0.0, 2.5, -20.0),
            Point::create(0.0, 1.0, 0.0),
            Vector::create(2.0, 3.0, 0.0)
        ) * Matrix::rotate_x(-PI/2.0) * Matrix::rotate_y(PI/8.0));

    match command.as_str() {
        "create_object" => {
            let group = OBJParser::parse(filename);
            println!("Parsed into group. Time {}", start.elapsed().as_secs());

            let world = create_default_world_with_group(group);
            println!("Created World. Time {}", start.elapsed().as_secs());

            let canvas = camera.render(world);
            println!("Rendered World. Time {}", start.elapsed().as_secs());

            let mut path = PathBuf::from(filename);
            path.set_extension("ppm");
            canvas.convert_to_ppm_and_save(format!("{}", path.file_name().unwrap().to_str().unwrap()));
            println!("Finished {} {}. Final Time {}", command, filename, start.elapsed().as_secs());
        }
        "convert_png_to_obj" => {
            let world = create_default_world_with_group(Group(features::shapes::group::Group::create()).create());
            println!("Finished {} {}. Final Time {}", command, filename, start.elapsed().as_secs());
            println!("Created World. Time {}", start.elapsed().as_secs());

            let canvas = camera.render(world);
            println!("Rendered World. Time {}", start.elapsed().as_secs());
            canvas.convert_png_to_obj(filename.to_string(), output_file.to_string(), 0.2);

            let group = OBJParser::parse(output_file);
            let world = create_default_world_with_group(group);
            println!("Created World. Time {}", start.elapsed().as_secs());
            let canvas = camera.render(world);
            println!("Rendered World. Time {}", start.elapsed().as_secs());
            let path = PathBuf::from(filename);
            canvas.convert_to_ppm_and_save(format!("{}", path.file_name().unwrap().to_str().unwrap()));
            canvas.convert_to_png_and_save(filename.to_string(), final_file.to_string()).expect("TODO: panic message");

        }
        _ => {
            println!("Finished {} {}. Final Time {}", command, filename, start.elapsed().as_secs());
        }
    }
}
