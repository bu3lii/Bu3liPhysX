use crate::ray::{Ray, Raycastable};
use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub point: Vec3,
    normal: Vec3,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3) -> Self {
        assert!(normal != Vec3::zero(), "normal must be nonzero");

        Plane {
            point: point,
            normal: normal.normalize(),
        }
    }

    pub fn normal(&self) -> Vec3 {
        self.normal
    }

    pub fn signed_distance(&self, point: Vec3) -> f32 {
        (point - self.point).dot(&self.normal())
    }
}

impl Raycastable for Plane {
    fn intersect(&self, ray: &Ray) -> Option<f32> {
        let numerator = -self.signed_distance(ray.origin);
        let denominator = ray.direction().dot(&self.normal());

        if denominator.abs() < 1e-6 {
            return None;
        }

        let t = numerator / denominator;

        if t < 0.0 { None } else { Some(t) }
    }

    fn normal_at(&self, _point: Vec3) -> Vec3 {
        self.normal()
    }
}
