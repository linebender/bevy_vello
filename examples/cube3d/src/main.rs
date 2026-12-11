use bevy::{
    camera_controller::free_camera::{FreeCamera, FreeCameraPlugin},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_asset::RenderAssets,
        render_resource::{
            Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
        },
        renderer::{RenderDevice, RenderQueue},
        texture::GpuImage,
    },
};
use bevy_vello::{VelloPlugin, prelude::*, render::VelloRenderer};

#[derive(Component, Clone, ExtractComponent)]
#[extract_app(bevy::render::RenderApp)]
pub struct VelloTarget(Handle<Image>);

// Marks the main pass cube, to which the texture is applied.
#[derive(Component)]
struct MainPassCube;

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins)
        .add_plugins(FreeCameraPlugin)
        .add_plugins(VelloPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(Update, cube_rotator_system)
        .add_plugins(ExtractComponentPlugin::<VelloTarget>::default());

    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app.add_systems(
        Render,
        render_texture
            .in_set(RenderSystems::Render)
            .run_if(resource_exists::<RenderDevice>),
    );

    app.run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let size = Extent3d {
        width: 512,
        height: 512,
        ..default()
    };
    // This is the texture that will be rendered to.
    let mut image = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        },
        ..default()
    };

    // fill image.data with zeroes
    image.resize(size);

    let image_handle = images.add(image);

    // This material has the texture that has been rendered.
    let material_handle = materials.add(StandardMaterial {
        base_color_texture: Some(image_handle.clone()),
        reflectance: 0.02,
        unlit: false,
        ..default()
    });
    // Main pass cube, with material containing the rendered first pass texture.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.0, 4.0, 4.0))),
        MeshMaterial3d(material_handle),
        Transform::from_xyz(0.0, 0.0, 1.5)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::PI / 5.0)),
        MainPassCube,
    ));
    // The main pass camera.
    commands
        .spawn(PointLight::default())
        .insert(Transform::from_translation(Vec3::new(0.0, 0.0, 10.0)));

    commands
        .spawn((Camera3d::default(), FreeCamera::default()))
        .insert(Transform::from_xyz(0.0, 0.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y));

    commands.spawn(VelloTarget(image_handle));
}

fn render_texture(
    mut renderer: ResMut<VelloRenderer>,
    target: Single<&VelloTarget>,
    device: Res<RenderDevice>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
    time: Res<Time>,
) {
    let Some(gpu_image) = gpu_images.get(target.0.id()) else {
        return;
    };
    let mut scene = vello_gpu::Scene::new(512, 512);
    scene.set_paint(peniko::Color::WHITE);
    scene.fill_rect(&kurbo::Rect::new(0., 0., 512., 512.));
    // Animate the scene
    let sin_time = time.elapsed_secs().sin().mul_add(0.5, 0.5);
    let c = Vec3::lerp(
        Vec3::new(-1.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 1.0),
        sin_time + 0.5,
    );
    scene.set_paint(peniko::Color::new([c.x, c.y, c.z, 1.]));
    scene.set_transform(kurbo::Affine::translate((128., 128.)));
    scene.fill_path(&kurbo::Shape::to_path(
        &kurbo::RoundedRect::new(0., 0., 256., 256., f64::from(sin_time) * 128.),
        0.1,
    ));
    let mut encoder = device.create_command_encoder(&default());
    let renderer = &mut *renderer;
    renderer
        .renderer
        .render(
            &scene,
            renderer.resources.get(),
            &mut encoder,
            vello_gpu::RenderTarget {
                view: &gpu_image.texture_view,
                depth_view: None,
            },
            &default(),
            default(),
        )
        .unwrap();
    queue.submit([encoder.finish()]);
}

/// Rotates the outer cube (main pass)
fn cube_rotator_system(time: Res<Time>, mut query: Query<&mut Transform, With<MainPassCube>>) {
    for mut transform in &mut query {
        transform.rotate_x(1.0 * time.delta_secs());
        transform.rotate_y(0.7 * time.delta_secs());
    }
}
