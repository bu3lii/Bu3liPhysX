use crate::vec3::Vec3;

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Sphere {
    pub center: Vec3,
    radius: f32,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32) -> Self {
        assert!(radius > 0.0 && radius.is_finite(), "radius must be nonzero and finite");

        Sphere {center, radius}
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn contains(&self, point: Vec3) -> bool {
        (point-self.center).magnitude_squared() <= self.radius().powi(2)
    }
}