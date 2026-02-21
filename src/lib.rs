use bevy::{
    camera::RenderTarget, prelude::*, render::render_resource::TextureFormat, window::PrimaryWindow,
};

pub mod material2d;

pub struct HonalanPlugin;

impl Plugin for HonalanPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "material2d")]
        app.add_plugins(material2d::AnaglyphCompositorPlugin);

        app.add_observer(on_binocular_add)
            .add_observer(on_binocular_remove)
            .add_systems(Update, sync_stereoscopic_offset);
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Binocular {
    /// 瞳距 (Interpupillary Distance)
    pub ipd: f32,
    pub focal_length: f32, // 决定两眼画面的重合平面
}

impl Default for Binocular {
    fn default() -> Self {
        Self {
            ipd: 0.064, // 标准瞳距 64mm
            focal_length: 10.0,
        }
    }
}

#[derive(Component)]
struct BinocularRightEye {
    left_camera: Entity,
}

#[derive(Component)]
struct BinocularLeftEye;

#[derive(Component)]
struct BinocularBuffers {
    left_texture: Handle<Image>,
    right_texture: Handle<Image>,
    #[allow(unused)]
    right_eye: Entity,
}

fn on_binocular_add(
    binocular_add: On<Add, Binocular>,
    mut commands: Commands,
    left_eyes: Query<&Projection, With<Camera3d>>,
    mut images: ResMut<Assets<Image>>,
    primary_window: Single<&Window, With<PrimaryWindow>>,
) {
    let Ok(projection) = left_eyes.get(binocular_add.entity) else {
        error!(
            "{}必须添加到具有{}的实体",
            stringify!(Binocular),
            stringify!(Camera3d)
        );
        return;
    };

    let target_texture = Image::new_target_texture(
        primary_window.physical_width(),
        primary_window.physical_height(),
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    let left_texture = images.add(target_texture.clone());
    let right_texture = images.add(target_texture);

    let right_eye = commands
        .spawn((
            Camera3d::default(),
            projection.clone(),
            BinocularRightEye {
                left_camera: binocular_add.entity,
            },
            RenderTarget::Image(right_texture.clone().into()),
        ))
        .set_parent_in_place(binocular_add.entity)
        .id();

    commands.entity(binocular_add.entity).insert((
        BinocularLeftEye,
        RenderTarget::Image(left_texture.clone().into()),
        BinocularBuffers {
            left_texture,
            right_texture,
            right_eye,
        },
    ));
}

fn on_binocular_remove(
    binocular_remove: On<Remove, Binocular>,
    mut commands: Commands,
    right_eyes: Query<(Entity, &BinocularRightEye)>,
) {
    // 找到并删除对应的右眼摄像机
    for (entity, right_eye) in right_eyes.iter() {
        if right_eye.left_camera == binocular_remove.entity {
            commands.entity(entity).log_components();
            // TODO: 没有 despawn_recursive()
            // commands.entity(entity).despawn_recursive();

            // 恢复左眼到窗口渲染
            commands
                .entity(binocular_remove.entity)
                .insert(RenderTarget::Window(Default::default()))
                .remove::<BinocularBuffers>();
        }
    }
}

/// 同步更新右眼摄像机的本地位置 (local transform).
///
/// 调度: [Update]
fn sync_stereoscopic_offset(
    binoculars: Query<&Binocular, (With<BinocularLeftEye>, Changed<Binocular>)>,
    right_eyes: Query<(&mut Transform, &BinocularRightEye)>,
) {
    for (mut transform, right_eye) in right_eyes {
        if let Ok(binocular) = binoculars.get(right_eye.left_camera) {
            // 右眼相对于左眼向右偏移
            transform.translation = Vec3::X * binocular.ipd;

            // 如果需要焦点汇聚 (Toe-in)
            // 计算旋转角度使视轴交汇在 binocular.focal_distance 处
            let theta = (binocular.ipd / 2.0 / binocular.focal_length).atan();
            transform.rotation = Quat::from_rotation_y(-theta);
        }
    }
}
