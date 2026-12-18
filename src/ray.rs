use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    direction: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    pub distance: f32,
    pub point: Vec3,
    pub normal: Vec3,
}

pub trait Raycastable {
    fn intersect(&self, ray: &Ray) -> Option<f32>;
    fn normal_at(&self, point: Vec3) -> Vec3;
    fn raycast(&self, ray: &Ray) -> Option<RayHit> {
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

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        assert!(direction != Vec3::zero(), "direction must be nonzero");
        Ray {
            origin,
            direction: direction.normalize(),
        }
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn at(&self, t: f32) -> Vec3 {
        assert!(t >= 0.0 && t.is_finite(), "t must be positive and finite");
        self.origin + self.direction() * t
    }
}
