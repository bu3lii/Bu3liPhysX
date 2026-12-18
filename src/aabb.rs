use crate::ray::{Ray, RayHit};
use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    min: Vec3,
    max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        assert!(
            (min.x <= max.x) && (min.y <= max.y) && (min.z <= max.z),
            "max must be larger than or equal to min"
        );

        Aabb { min: min, max: max }
    }

    pub fn min(&self) -> Vec3 {
        self.min
    }

    pub fn max(&self) -> Vec3 {
        self.max
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) / 2.0
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    pub fn half_extents(&self) -> Vec3 {
        self.size() / 2.0
    }

    pub fn volume(&self) -> f32 {
        let size = self.size();
        size.x * size.y * size.z
    }

    pub fn contains(&self, point: Vec3) -> bool {
        (self.min().x <= point.x && point.x <= self.max().x)
            && (self.min().y <= point.y && point.y <= self.max().y)
            && (self.min().z <= point.z && point.z <= self.max().z)
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        let amin = self.min();
        let amax = self.max();
        let bmin = other.min();
        let bmax = other.max();

        let first = (amin.x <= bmax.x) && (amin.y <= bmax.y) && (amin.z <= bmax.z);
        let second = (amax.x >= bmin.x) && (amax.y >= bmin.y) && (amax.z >= bmin.z);

        first && second
    }

    fn slab_intersection(min: f32, max: f32, origin: f32, direction: f32) -> Option<(f32, f32)> {
        if direction == 0.0 {
            if min <= origin && origin <= max {
                return Some((f32::NEG_INFINITY, f32::INFINITY));
            }
            return None;
        }

        let t1 = (min - origin) / direction;
        let t2 = (max - origin) / direction;

        let t_near = t1.min(t2);
        let t_far = t1.max(t2);

        Some((t_near, t_far))
    }

    pub fn intersect(&self, ray: &Ray) -> Option<f32> {
        let (t_near_x, t_far_x) =
            Self::slab_intersection(self.min().x, self.max().x, ray.origin.x, ray.direction().x)?;
        let (t_near_y, t_far_y) =
            Self::slab_intersection(self.min().y, self.max().y, ray.origin.y, ray.direction().y)?;
        let (t_near_z, t_far_z) =
            Self::slab_intersection(self.min().z, self.max().z, ray.origin.z, ray.direction().z)?;

        let t_enter = t_near_x.max(t_near_y).max(t_near_z);
        let t_exit = t_far_x.min(t_far_y).min(t_far_z);

        if t_enter > t_exit || t_exit < 0.0{
            None
        } else if t_enter >= 0.0 {
            Some(t_enter)
        } else {
            Some(t_exit)
        }
    }

    pub fn normal_at(&self, point: Vec3) -> Vec3 {
        let d_x = (point.x-self.max().x).abs();
        let d_nx = (point.x-self.min().x).abs();
        let d_y = (point.y-self.max().y).abs();
        let d_ny = (point.y-self.min().y).abs();
        let d_z = (point.z-self.max().z).abs();
        let d_nz = (point.z-self.min().z).abs();

        let faces = [
            (d_x, Vec3::new(1.0, 0.0, 0.0)),
            (d_nx, Vec3::new(-1.0, 0.0, 0.0)),
            (d_y, Vec3::new(0.0, 1.0, 0.0)),
            (d_ny, Vec3::new(0.0, -1.0, 0.0)),
            (d_z, Vec3::new(0.0, 0.0, 1.0)),
            (d_nz, Vec3::new(0.0, 0.0, -1.0)),
        ];

        let (mut closest_distance, mut closest_normal) = faces[0];

        for (distance,normal) in faces {
            if closest_distance > distance {
                closest_distance = distance;
                closest_normal = normal;
            }
        }

        closest_normal
    }

    pub fn raycast(&self, ray: &Ray) -> Option<RayHit> {
        let distance = self.intersect(ray)?;
        let point = ray.at(distance);
        let normal = self.normal_at(point);

        Some(RayHit{distance,point,normal})
    }
}
