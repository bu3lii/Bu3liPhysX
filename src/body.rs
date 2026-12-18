use crate::vec3::Vec3;

#[derive(Debug)]
pub struct Body {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    force: Vec3,
    mass: f32,
    inverse_mass: f32,
    body_type: BodyType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyType {
    Dynamic,
    Static,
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
            inverse_mass: 1.0 / mass,
            body_type: BodyType::Dynamic,
        }
    }

    pub fn new_static(position: Vec3) -> Self {
        Body {
            position,
            velocity: Vec3::zero(),
            acceleration: Vec3::zero(),
            force: Vec3::zero(),
            mass: 1.0,
            inverse_mass: 0.0,
            body_type: BodyType::Static,
        }
    }

    pub fn mass(&self) -> f32 {
        self.mass
    }

    pub fn inverse_mass(&self) -> f32 {
        self.inverse_mass
    }

    pub fn set_mass(&mut self, new: f32) {
        assert!(
            new > 0.0 && new.is_finite() && !self.is_static(),
            "Mass must be a non infinite positive number"
        );

        self.mass = new;
        self.inverse_mass = 1.0 / self.mass();
    }

    pub fn apply_force(&mut self, force: Vec3) {
        if self.is_static() {
            return;
        }
        self.force += force;
    }

    pub fn clear_forces(&mut self) {
        self.force = Vec3::zero();
    }

    pub fn calculate_acceleration(&mut self) {
        self.acceleration = self.force * self.inverse_mass();
    }

    pub fn integrate(&mut self, dt: f32) {
        assert!(dt > 0.0 && dt.is_finite(), "dt must be positive and finite");

        if self.is_static() {
            self.acceleration = Vec3::zero();
            self.clear_forces();
            return;
        }

        self.calculate_acceleration();
        self.velocity += self.acceleration * dt;
        self.position += self.velocity * dt;
        self.clear_forces();
    }

    pub fn apply_gravity(&mut self, gravity: Vec3) {
        self.apply_force(self.mass * gravity);
    }

    pub fn momentum(&self) -> Vec3 {
        self.mass * self.velocity
    }

    pub fn apply_impulse(&mut self, impulse: Vec3) {
        self.velocity += impulse * self.inverse_mass();
    }

    pub fn is_static(&self) -> bool {
        self.body_type == BodyType::Static
    }
}

#[cfg(test)]
mod tests {
    use super::Body;
    use crate::vec3::Vec3;

    #[test]
    fn test_constructor() {
        let new = Body::new(Vec3::zero(), 2.0);

        assert_eq!(new.inverse_mass(), 0.5);
    }

    #[test]
    fn test_mass_change() {
        let mut new = Body::new(Vec3::zero(), 2.0);
        new.set_mass(4.0);

        assert_eq!(new.inverse_mass(), 0.25)
    }

    #[test]
    #[should_panic]
    fn test_invalid_mass() {
        Body::new(Vec3::zero(), 0.0);
    }

    #[test]
    #[should_panic]
    fn test_static_mass_change() {
        let mut new = Body::new_static(Vec3::zero());

        new.set_mass(3.0);
    }

    #[test]
    #[should_panic]
    fn test_invalid_timestep() {
        let mut new = Body::new(Vec3::zero(), 2.0);

        new.integrate(-1.0);
    }

    #[test]
    fn test_force_accumulation() {
        let mut new = Body::new(Vec3::zero(), 2.0);

        new.apply_force(Vec3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        });
        new.apply_force(Vec3 {
            x: 6.0,
            y: 0.0,
            z: 0.0,
        });
        new.calculate_acceleration();

        assert_eq!(
            new.acceleration,
            Vec3 {
                x: 8.0,
                y: 0.0,
                z: 0.0
            }
        )
    }

    #[test]
    fn test_force_clearing() {
        let mut new = Body::new(Vec3::zero(), 2.0);

        new.apply_force(Vec3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        });
        new.calculate_acceleration();
        new.clear_forces();
        new.calculate_acceleration();

        assert_eq!(new.acceleration, Vec3::zero());
    }

    #[test]
    fn test_integration() {
        let mut new = Body::new(Vec3::zero(), 2.0);

        new.apply_force(Vec3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        });
        new.integrate(0.1);

        assert_eq!(
            new.velocity,
            Vec3 {
                x: 0.5,
                y: 0.0,
                z: 0.0
            }
        );
        assert_eq!(
            new.position,
            Vec3 {
                x: 0.05,
                y: 0.0,
                z: 0.0
            }
        );
    }

    #[test]
    fn test_gravity() {
        let mut one = Body::new(Vec3::zero(), 2.0);
        let mut two = Body::new(Vec3::zero(), 5.0);

        one.apply_gravity(Vec3 {
            x: 0.0,
            y: 9.8,
            z: 0.0,
        });
        one.calculate_acceleration();
        two.apply_gravity(Vec3 {
            x: 0.0,
            y: 9.8,
            z: 0.0,
        });
        two.calculate_acceleration();

        assert_eq!(one.acceleration == two.acceleration, true);
    }

    #[test]
    fn test_impulse() {
        let mut new = Body::new(Vec3::zero(), 2.0);

        new.apply_impulse(Vec3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        });

        assert_eq!(
            new.velocity,
            Vec3 {
                x: 5.0,
                y: 0.0,
                z: 0.0
            }
        );
    }

    #[test]
    fn test_momentum() {
        let mut new = Body::new(Vec3::zero(), 2.0);

        new.velocity = Vec3 {
            x: 5.0,
            y: 0.0,
            z: 0.0,
        };

        assert_eq!(
            new.momentum(),
            Vec3 {
                x: 10.0,
                y: 0.0,
                z: 0.0
            }
        );
    }

    #[test]
    fn test_static_body() {
        let mut new = Body::new_static(Vec3::zero());

        new.apply_force(Vec3 {
            x: 10.0,
            y: 100.0,
            z: 500.0,
        });
        new.apply_impulse(Vec3 {
            x: 800.0,
            y: 800.0,
            z: 800.0,
        });
        new.integrate(0.1);

        assert_eq!(new.position, Vec3::zero());
        assert_eq!(new.velocity, Vec3::zero());
        assert_eq!(new.acceleration, Vec3::zero());
        assert_eq!(new.inverse_mass(), 0.0)
    }
}
