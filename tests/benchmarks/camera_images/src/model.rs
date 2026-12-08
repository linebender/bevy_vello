use bevy::prelude::*;

// Bake the colored ellipsoids into a single mesh for each camera.
pub fn model(sphere: &Mesh, blue: Color, coral: Color) -> Mesh {
    let cream = Color::srgb_u8(255, 247, 217);
    let ink = Color::srgb_u8(28, 35, 48);
    let orange = Color::srgb_u8(249, 167, 61);
    let pom = Color::srgb_u8(255, 204, 135);
    let mut mesh: Option<Mesh> = None;
    let mut oval = |color: Color, translation: Vec3, scale: Vec3, tilt: f32| {
        let mut part = sphere.clone().transformed_by(Transform {
            translation,
            scale,
            rotation: Quat::from_rotation_z(tilt),
        });
        part.insert_attribute(
            Mesh::ATTRIBUTE_COLOR,
            vec![color.to_linear().to_f32_array(); part.count_vertices()],
        );
        if let Some(model) = &mut mesh {
            model.merge(&part).unwrap();
        } else {
            mesh = Some(part);
        }
    };
    oval(
        blue,
        Vec3::new(0., 0.99, 0.),
        Vec3::new(0.65, 0.9, 0.55),
        0.,
    );
    oval(
        cream,
        Vec3::new(0., 0.91, 0.32),
        Vec3::new(0.49, 0.68, 0.29),
        0.,
    );
    oval(
        blue,
        Vec3::new(0., 1.77, 0.),
        Vec3::new(0.54, 0.54, 0.50),
        0.,
    );
    for side in [-1., 1.] {
        oval(
            orange,
            Vec3::new(side * 0.30, 0.15, 0.21),
            Vec3::new(0.28, 0.14, 0.41),
            0.,
        );
        oval(
            blue,
            Vec3::new(side * 0.61, 1.06, 0.),
            Vec3::new(0.18, 0.54, 0.24),
            side * 0.31,
        );
        oval(
            cream,
            Vec3::new(side * 0.17, 1.83, 0.42),
            Vec3::new(0.18, 0.22, 0.10),
            -side * 0.1,
        );
        oval(
            ink,
            Vec3::new(side * 0.15, 1.84, 0.505),
            Vec3::new(0.067, 0.093, 0.035),
            0.,
        );
        oval(
            cream,
            Vec3::new(side * 0.15 - 0.014, 1.875, 0.537),
            Vec3::splat(0.022),
            0.,
        );
    }
    oval(
        orange,
        Vec3::new(0., 1.62, 0.50),
        Vec3::new(0.23, 0.11, 0.23),
        0.,
    );
    oval(
        coral,
        Vec3::new(0., 2.14, -0.025),
        Vec3::new(0.51, 0.34, 0.48),
        -0.06,
    );
    oval(
        coral,
        Vec3::new(0., 2.085, 0.),
        Vec3::new(0.56, 0.14, 0.51),
        -0.06,
    );
    oval(pom, Vec3::new(0.06, 2.50, -0.04), Vec3::splat(0.145), 0.);
    mesh.unwrap()
}
