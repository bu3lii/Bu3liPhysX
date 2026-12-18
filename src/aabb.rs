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
}
