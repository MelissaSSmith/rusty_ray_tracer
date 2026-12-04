use crate::features::bounding_box::BoundingBox;
use crate::features::ray::Ray;
use crate::features::world::World;
use linear_algebra::matrix::Matrix;
use linear_algebra::point::Point;
use linear_algebra::tuple_trait::Tuple;
use linear_algebra::vector::Vector;

use canvas_draw::canvas::Canvas;
use canvas_draw::color::consts::BLACK;
use core::f64::consts::PI;
use rayon::prelude::*;

pub struct Camera {
    h_size: i32,
    v_size: i32,
    field_of_view: f64,
    transform: Matrix,
    inverse_transform: Matrix,
    half_width: f64,
    half_height: f64,
    pixel_size: f64,
    origin: Point,
}

struct PixelSize {
    half_width: f64,
    half_height: f64,
    pixel_size: f64,
}

impl Camera {
    pub fn create(h_size: i32, v_size: i32, field_of_view: f64) -> Camera {
        let pixel_size = Camera::calculate_pixel_size(h_size, v_size, field_of_view);
        let transform = Matrix::identity();
        Camera {
            h_size,
            v_size,
            field_of_view,
            transform,
            inverse_transform: transform.inverse(),
            half_width: pixel_size.half_width,
            half_height: pixel_size.half_height,
            pixel_size: pixel_size.pixel_size,
            origin: transform.inverse() * Point::zero(),
        }
    }

    pub(crate) fn fit_to_bounds(
        bounds: BoundingBox,
        h_size: i32,
        v_size: i32,
        field_of_view: f64,
    ) -> Result<Camera, String> {
        if h_size <= 0
            || v_size <= 0
            || !field_of_view.is_finite()
            || field_of_view <= 0.0
            || field_of_view >= PI
        {
            return Err(String::from(
                "Camera dimensions and field of view must be valid",
            ));
        }

        let minimum = bounds.minimum();
        let maximum = bounds.maximum();
        let coordinates = [
            minimum.x(),
            minimum.y(),
            minimum.z(),
            maximum.x(),
            maximum.y(),
            maximum.z(),
        ];
        if coordinates.iter().any(|coordinate| !coordinate.is_finite()) {
            return Err(String::from(
                "Cannot frame a model with empty or non-finite bounds",
            ));
        }
        if minimum.x() > maximum.x() || minimum.y() > maximum.y() || minimum.z() > maximum.z() {
            return Err(String::from("Cannot frame a model with inverted bounds"));
        }

        let center = Point::create(
            minimum.x() / 2.0 + maximum.x() / 2.0,
            minimum.y() / 2.0 + maximum.y() / 2.0,
            minimum.z() / 2.0 + maximum.z() / 2.0,
        );
        let width = maximum.x() - minimum.x();
        let height = maximum.y() - minimum.y();
        let depth = maximum.z() - minimum.z();
        let radius = width.hypot(height).hypot(depth) / 2.0;
        if !radius.is_finite() || radius <= 0.0 {
            return Err(String::from("Cannot frame a model with degenerate bounds"));
        }

        let aspect = h_size as f64 / v_size as f64;
        let half_view = (field_of_view / 2.0).tan();
        let limiting_half_angle = if aspect >= 1.0 {
            (half_view / aspect).atan()
        } else {
            (half_view * aspect).atan()
        };
        let distance = radius / limiting_half_angle.sin() * 1.2;
        let camera_offset = Vector::create(0.25, 0.12, -1.0).normalize() * distance;
        let camera_position = center + camera_offset;
        let transform =
            Matrix::view_transform(camera_position, center, Vector::create(0.0, 1.0, 0.0));

        Ok(Camera::create(h_size, v_size, field_of_view).with_transform(transform))
    }

    fn ray_for_pixel(&self, px: i32, py: i32) -> Ray {
        let x_offset = (px as f64 + 0.5) * self.pixel_size;
        let y_offset = (py as f64 + 0.5) * self.pixel_size;

        let world_x = self.half_width - x_offset;
        let world_y = self.half_height - y_offset;

        let pixel = self.inverse_transform * Point::create(world_x, world_y, -1.0);
        let direction = (pixel - self.origin).normalize();

        Ray::create(self.origin, direction)
    }

    pub fn render(&self, world: World) -> Canvas {
        let canvas = Canvas::create(self.h_size, self.v_size, BLACK);

        canvas.pixels().par_iter_mut().for_each(|mut map_value| {
            let x_y = canvas.get_x_y(map_value.key());
            let x = x_y.0;
            let y = x_y.1;

            let ray = self.ray_for_pixel(x, y);
            *map_value = world.color_at(&ray);
        });

        canvas
    }

    pub fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform;
        self.inverse_transform = self.transform.inverse();
        self.origin = self.inverse_transform * self.origin;
    }

    pub fn with_transform(self, transform: Matrix) -> Camera {
        Camera {
            transform,
            inverse_transform: transform.inverse(),
            origin: transform.inverse() * self.origin,
            ..self
        }
    }

    fn calculate_pixel_size(h_size: i32, v_size: i32, field_of_view: f64) -> PixelSize {
        let half_view = (field_of_view / 2.0).tan();
        let aspect = h_size as f64 / v_size as f64;
        let mut pixel_size = PixelSize::create();
        if aspect >= 1.0 {
            pixel_size.half_width = half_view;
            pixel_size.half_height = half_view / aspect;
        } else {
            pixel_size.half_width = half_view * aspect;
            pixel_size.half_height = half_view;
        }
        pixel_size.pixel_size = (pixel_size.half_width * 2.0) / h_size as f64;
        pixel_size
    }
}

impl PixelSize {
    fn create() -> PixelSize {
        PixelSize {
            half_width: 0.0,
            half_height: 0.0,
            pixel_size: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::features::bounding_box::BoundingBox;
    use crate::features::camera::Camera;
    use crate::features::world::World;
    use canvas_draw::color::Color;
    use core::f64::consts::PI;
    use linear_algebra::f64_operations::Operations;
    use linear_algebra::matrix::Matrix;
    use linear_algebra::point::Point;
    use linear_algebra::tuple_trait::Tuple;
    use linear_algebra::vector::Vector;

    #[test]
    fn test_constructing_a_camera() {
        let camera = Camera::create(160, 120, PI / 2.0);

        assert_eq!(camera.h_size, 160);
        assert_eq!(camera.v_size, 120);
        assert_eq!(camera.field_of_view, PI / 2.0);
        assert_eq!(camera.transform, Matrix::identity());
    }

    #[test]
    fn test_pixel_size_for_a_horizontal_canvas() {
        let camera = Camera::create(200, 125, PI / 2.0);

        assert!(camera.pixel_size.equals(0.01));
    }

    #[test]
    fn test_pixel_size_for_a_vertical_canvas() {
        let camera = Camera::create(125, 200, PI / 2.0);

        assert!(camera.pixel_size.equals(0.01));
    }

    #[test]
    fn test_construct_a_ray_through_the_center_of_the_canvas() {
        let camera = Camera::create(201, 101, PI / 2.0);

        let ray = camera.ray_for_pixel(100, 50);

        assert_eq!(ray.direction(), Vector::create(0.0, 0.0, -1.0));
        assert_eq!(ray.origin(), Point::zero());
    }

    #[test]
    fn test_construct_ray_through_corner_of_the_canvas() {
        let camera = Camera::create(201, 101, PI / 2.0);

        let ray = camera.ray_for_pixel(0, 0);

        assert_eq!(ray.direction(), Vector::create(0.66519, 0.33259, -0.66851));
        assert_eq!(ray.origin(), Point::zero());
    }

    #[test]
    fn test_construct_ray_when_the_camera_is_transformed() {
        let mut camera = Camera::create(201, 101, PI / 2.0);
        camera.set_transform(Matrix::rotate_y(PI / 4.0) * Matrix::translate(0.0, -2.0, 5.0));

        let ray = camera.ray_for_pixel(100, 50);

        assert_eq!(
            ray.direction(),
            Vector::create(2.0_f64.sqrt() / 2.0, 0.0, -2.0_f64.sqrt() / 2.0)
        );
        assert_eq!(ray.origin(), Point::create(0.0, 2.0, -5.0));
    }

    #[test]
    fn test_render_a_world_with_a_camera() {
        let world = World::create_default();
        let mut camera = Camera::create(11, 11, PI / 2.0);
        let from = Point::create(0.0, 0.0, -5.0);
        let to = Point::zero();
        let up = Vector::create(0.0, 1.0, 0.0);
        camera.set_transform(Matrix::view_transform(from, to, up));

        let image = camera.render(world);

        let color = image.get_pixel(5, 5);
        assert!(color.equals(Color::create(0.38066, 0.47583, 0.2855)));
    }

    fn bounds(minimum: Point, maximum: Point) -> BoundingBox {
        BoundingBox::create()
            .with_minimum(minimum)
            .with_maximum(maximum)
    }

    fn assert_centered(camera: &Camera, center: Point) {
        let camera_center = camera.transform * center;
        assert!(camera_center.x().abs() < 1e-10);
        assert!(camera_center.y().abs() < 1e-10);
        assert!(camera_center.z() < 0.0);
    }

    #[test]
    fn fitted_camera_centers_a_model_at_the_origin() {
        let camera = Camera::fit_to_bounds(
            bounds(
                Point::create(-1.0, -2.0, -0.5),
                Point::create(1.0, 2.0, 0.5),
            ),
            300,
            300,
            PI / 2.0,
        )
        .unwrap();

        assert_centered(&camera, Point::zero());
    }

    #[test]
    fn fitted_camera_centers_an_offset_model() {
        let minimum = Point::create(8.0, -4.0, 11.0);
        let maximum = Point::create(12.0, 2.0, 13.0);
        let center = Point::create(10.0, -1.0, 12.0);
        let camera = Camera::fit_to_bounds(bounds(minimum, maximum), 300, 300, PI / 2.0).unwrap();

        assert_centered(&camera, center);
    }

    #[test]
    fn fitted_camera_frames_flat_geometry_inside_the_view() {
        let minimum = Point::create(-2.0, -1.0, 3.0);
        let maximum = Point::create(2.0, 1.0, 3.0);
        let camera = Camera::fit_to_bounds(bounds(minimum, maximum), 300, 300, PI / 2.0).unwrap();

        for x in [minimum.x(), maximum.x()] {
            for y in [minimum.y(), maximum.y()] {
                for z in [minimum.z(), maximum.z()] {
                    let point = camera.transform * Point::create(x, y, z);
                    let depth = -point.z();
                    assert!(depth > 0.0);
                    assert!(point.x().abs() / depth < camera.half_width);
                    assert!(point.y().abs() / depth < camera.half_height);
                }
            }
        }
    }

    #[test]
    fn fitted_camera_rejects_empty_and_degenerate_bounds() {
        assert!(Camera::fit_to_bounds(BoundingBox::create(), 300, 300, PI / 2.0).is_err());
        assert!(
            Camera::fit_to_bounds(bounds(Point::zero(), Point::zero()), 300, 300, PI / 2.0,)
                .is_err()
        );
    }
}
