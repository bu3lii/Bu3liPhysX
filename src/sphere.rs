use crate::ray::{Ray, RayHit};
use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    pub center: Vec3,
    radius: f32,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32) -> Self {
        assert!(
            radius > 0.0 && radius.is_finite(),
            "radius must be nonzero and finite"
        );

        Sphere { center, radius }
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn contains(&self, point: Vec3) -> bool {
        (point - self.center).magnitude_squared() <= self.radius().powi(2)
    }

    pub fn intersect(&self, ray: &Ray) -> Option<f32> {
        let oc = ray.origin - self.center;
        let a = ray.direction().dot(&ray.direction());
        let b = (2.0 * oc).dot(&ray.direction());
        let c = oc.dot(&oc) - self.radius().powi(2);

        let disc = b.powi(2) - (4.0 * a * c);

        if disc < 0.0 {
            return None;
        }

        let t1 = (-b + disc.sqrt()) / (2.0 * a);
        let t2 = (-b - disc.sqrt()) / (2.0 * a);

        if t2 >= 0.0 {
            Some(t2)
        } else if t1 >= 0.0 {
            Some(t1)
        } else {
            None
        }
    }

    pub fn normal_at(&self, point: Vec3) -> Vec3 {
        (point - self.center).normalize()
    }

    pub fn raycast(&self, ray: &Ray) -> Option<RayHit> {
        let distance = self.intersect(ray)?;
        let point = ray.at(distance);
        let normal = self.normal_at(point);

        Some(RayHit {
            distance,
            point,
            normal,
        })
    }
}
