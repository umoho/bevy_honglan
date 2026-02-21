#![cfg(feature = "material2d")]

use bevy::{
    asset::embedded_asset,
    prelude::*,
    render::render_resource::AsBindGroup,
    sprite_render::{Material2d, Material2dPlugin},
    window::PrimaryWindow,
};

use crate::BinocularBuffers;

pub(crate) struct AnaglyphCompositorPlugin;

impl Plugin for AnaglyphCompositorPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "anaglyph.wgsl");

        app.add_plugins(Material2dPlugin::<AnaglyphMaterial>::default())
            .add_systems(Update, setup_anaglyph_compositor);
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AnaglyphMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub left_texture: Handle<Image>,

    #[texture(2)]
    #[sampler(3)]
    pub right_texture: Handle<Image>,
}

impl Material2d for AnaglyphMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        concat!("embedded://", env!("CARGO_PKG_NAME"), "/anaglyph.wgsl").into()
    }
}

#[allow(unused)]
#[derive(Component)]
struct AnaglyphCompositor {
    left_camera: Entity,
}

/// 调度: [Update]
pub(crate) fn setup_anaglyph_compositor(
    mut commands: Commands,
    query: Query<(Entity, &BinocularBuffers), Added<BinocularBuffers>>,
    primary_window: Single<&Window, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<AnaglyphMaterial>>,
) {
    for (left_camera, buffers) in query {
        // 创建合成器 (Compositor)
        commands.spawn((Camera2d::default(), AnaglyphCompositor { left_camera }));

        // 渲染全屏矩形
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::default())),
            MeshMaterial2d(materials.add(AnaglyphMaterial {
                left_texture: buffers.left_texture.clone(),
                right_texture: buffers.right_texture.clone(),
            })),
            Transform::from_xyz(0.0, 0.0, 1.0).with_scale(Vec3::new(
                primary_window.width(),
                primary_window.height(),
                1.0,
            )),
            AnaglyphCompositor { left_camera },
        ));

        info!("已为左眼摄像机({})创建红蓝合成器", left_camera);
    }
}
