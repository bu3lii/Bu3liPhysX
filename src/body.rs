use crate::vec3::Vec3;

#[derive(Debug)]
pub struct Body {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    force: Vec3,
    mass: f32,
}

impl Body {
    pub fn new(position: Vec3, mass: f32) -> Self {
        assert!(mass > 0.0 && mass.is_finite(), "Mass must be positive");

        Body {
            position,
            velocity: Vec3::zero(),
            acceleration: Vec3::zero(),
            force: Vec3::zero(),
            mass,
        }
    }

    pub fn mass(&self) -> f32 {
        self.mass
    }

    pub fn set_mass(&mut self, new: f32) {
        assert!(
            new > 0.0 && new.is_finite(),
            "Mass must be a non infinite positive number"
        );

        self.mass = new;
    }

    pub fn apply_force(&mut self, force: Vec3) {
        self.force += force;
    }

    pub fn clear_forces(&mut self) {
        self.force = Vec3::zero();
    }

    pub fn calculate_acceleration(&mut self) {
        self.acceleration = self.force / self.mass;
    }

    pub fn integrate(&mut self, dt: f32) {
        assert!(dt > 0.0 && dt.is_finite(), "dt must be positive and finite");

        self.calculate_acceleration();
        self.velocity += self.acceleration * dt;
        self.position += self.velocity * dt;
        self.clear_forces();
    }
}
