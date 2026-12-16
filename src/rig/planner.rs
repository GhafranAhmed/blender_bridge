use super::archetypes::{
    build_armored_knight_from_spec, build_dire_wolf_from_spec, CharacterSpec, RigSpec,
};
use super::neural::predict_character_spec;
use crate::schema::{OutputPaths, ScenePlan};
use crate::spatial;
use crate::validator::{export_check, structural};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoneKeyframe {
    pub frame: u32,
    pub rotation_deg: [f32; 3],
    pub location_offset: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoneTrack {
    pub bone_name: String,
    pub keyframes: Vec<BoneKeyframe>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationClip {
    pub name: String,
    pub frame_start: u32,
    pub frame_end: u32,
    pub tracks: Vec<BoneTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RigBridgeRequest {
    pub protocol_version: u32,
    pub request_id: String,
    pub fps: u32,
    pub output_paths: OutputPaths,
    pub plan: ScenePlan,
    pub rig: RigSpec,
    pub clips: Vec<AnimationClip>,
}

fn scale_frame(base_frame: u32, speed_mult: f32) -> u32 {
    if base_frame <= 1 {
        return 1;
    }
    let scaled = 1.0 + ((base_frame - 1) as f32) / speed_mult.clamp(0.5, 2.0);
    (scaled.round() as u32).max(2)
}

fn scale_clip_dynamics(mut clip: AnimationClip, speed_mult: f32, swing_amp: f32, forward_lean: f32) -> AnimationClip {
    clip.frame_end = scale_frame(clip.frame_end, speed_mult);
    for track in &mut clip.tracks {
        let is_spine_or_root = track.bone_name == "Spine" || track.bone_name == "Root";
        for kf in &mut track.keyframes {
            kf.frame = scale_frame(kf.frame, speed_mult);
            kf.rotation_deg[0] *= swing_amp;
            kf.rotation_deg[1] *= swing_amp;
            kf.rotation_deg[2] *= swing_amp;
            if is_spine_or_root {
                kf.rotation_deg[0] += forward_lean;
            }
        }
    }
    clip
}

pub fn knight_clips_from_spec(spec: &CharacterSpec) -> Vec<AnimationClip> {
    let lean = match spec.temperament_idx {
        1 => 8.0,  // Berserker aggressive forward stance
        2 => -4.0, // Juggernaut upright heavy stance
        3 => 5.0,  // Swift scout agile lean
        _ => 0.0,
    };

    knight_clips()
        .into_iter()
        .map(|c| scale_clip_dynamics(c, spec.speed_mult, spec.swing_amp, lean))
        .collect()
}

pub fn wolf_clips_from_spec(spec: &CharacterSpec) -> Vec<AnimationClip> {
    let lean = match spec.temperament_idx {
        1 => 6.0,
        3 => 4.0,
        _ => 0.0,
    };

    wolf_clips()
        .into_iter()
        .map(|c| scale_clip_dynamics(c, spec.speed_mult, spec.swing_amp, lean))
        .collect()
}

pub fn knight_clips() -> Vec<AnimationClip> {
    vec![
        AnimationClip {
            name: "Idle".into(),
            frame_start: 1,
            frame_end: 49,
            tracks: vec![
                BoneTrack {
                    bone_name: "Spine".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [4.5, 0.0, 0.0], location_offset: [0.0, 0.0, 0.008] },
                        BoneKeyframe { frame: 49, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Arm_R".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-18.0, 0.0, 6.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [-24.0, 0.0, 8.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 49, rotation_deg: [-18.0, 0.0, 6.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Arm_L".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-14.0, 0.0, -8.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [-10.0, 0.0, -6.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 49, rotation_deg: [-14.0, 0.0, -8.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
            ],
        },
        AnimationClip {
            name: "Walk".into(),
            frame_start: 1,
            frame_end: 33,
            tracks: vec![
                BoneTrack {
                    bone_name: "Root".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [0.0, 0.0, -4.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 9, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.025] },
                        BoneKeyframe { frame: 17, rotation_deg: [0.0, 0.0, 4.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.025] },
                        BoneKeyframe { frame: 33, rotation_deg: [0.0, 0.0, -4.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Leg_L".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [32.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 17, rotation_deg: [-32.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 33, rotation_deg: [32.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Leg_R".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-32.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 17, rotation_deg: [32.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 33, rotation_deg: [-32.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Arm_L".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-26.0, 0.0, -6.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 17, rotation_deg: [18.0, 0.0, -6.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 33, rotation_deg: [-26.0, 0.0, -6.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Arm_R".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [18.0, 0.0, 6.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 17, rotation_deg: [-28.0, 0.0, 6.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 33, rotation_deg: [18.0, 0.0, 6.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
            ],
        },
        AnimationClip {
            name: "Attack".into(),
            frame_start: 1,
            frame_end: 37,
            tracks: vec![
                BoneTrack {
                    bone_name: "Spine".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 13, rotation_deg: [-16.0, 0.0, 22.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 23, rotation_deg: [24.0, 0.0, -26.0], location_offset: [0.0, -0.05, 0.0] },
                        BoneKeyframe { frame: 37, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Arm_R".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-18.0, 0.0, 6.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 13, rotation_deg: [-115.0, 12.0, 16.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 23, rotation_deg: [35.0, -10.0, -18.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 37, rotation_deg: [-18.0, 0.0, 6.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Forearm_R".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-10.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 13, rotation_deg: [-38.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 23, rotation_deg: [12.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 37, rotation_deg: [-10.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Leg_L".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 19, rotation_deg: [24.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 37, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
            ],
        },
    ]
}

pub fn wolf_clips() -> Vec<AnimationClip> {
    vec![
        AnimationClip {
            name: "Idle".into(),
            frame_start: 1,
            frame_end: 49,
            tracks: vec![
                BoneTrack {
                    bone_name: "Head".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [0.0, 0.0, -8.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [-6.0, 0.0, 10.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 49, rotation_deg: [0.0, 0.0, -8.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Tail".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [8.0, 0.0, -24.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [12.0, 0.0, 24.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 49, rotation_deg: [8.0, 0.0, -24.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
            ],
        },
        AnimationClip {
            name: "Walk".into(),
            frame_start: 1,
            frame_end: 25,
            tracks: vec![
                BoneTrack {
                    bone_name: "FrontLeg_L".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 13, rotation_deg: [-34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "FrontLeg_R".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 13, rotation_deg: [34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [-34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "BackLeg_L".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [-34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 13, rotation_deg: [34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [-34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "BackLeg_R".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 13, rotation_deg: [-34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 25, rotation_deg: [34.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
            ],
        },
        AnimationClip {
            name: "Attack".into(),
            frame_start: 1,
            frame_end: 33,
            tracks: vec![
                BoneTrack {
                    bone_name: "Root".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 16, rotation_deg: [-22.0, 0.0, 0.0], location_offset: [0.0, -0.18, 0.16] },
                        BoneKeyframe { frame: 33, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
                BoneTrack {
                    bone_name: "Head".into(),
                    keyframes: vec![
                        BoneKeyframe { frame: 1, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 16, rotation_deg: [18.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                        BoneKeyframe { frame: 33, rotation_deg: [0.0, 0.0, 0.0], location_offset: [0.0, 0.0, 0.0] },
                    ],
                },
            ],
        },
    ]
}

pub fn generate_rigged_character_from_prompt(prompt: &str, out_name: &str) -> Result<(), String> {
    let spec = predict_character_spec(prompt, "checkpoints/char_v1")?;
    println!("Prompt: \"{}\"", prompt);
    println!("Neural Character & Motion Prediction: {:?}", spec);

    let (mut plan, rig, clips, archetype_label) = if spec.archetype_idx == 1 {
        let (p, r) = build_dire_wolf_from_spec(out_name, &spec);
        (p, r, wolf_clips_from_spec(&spec), "Quadruped Dire Wolf")
    } else {
        let (p, r) = build_armored_knight_from_spec(out_name, &spec);
        (p, r, knight_clips_from_spec(&spec), "Humanoid Armored Knight")
    };

    structural::validate_structural(&plan)?;
    spatial::resolve_scene_constraints(&mut plan)?;

    let req = RigBridgeRequest {
        protocol_version: 1,
        request_id: out_name.into(),
        fps: 24,
        output_paths: OutputPaths {
            blend_path: format!("generated/{}.blend", out_name),
            glb_path: format!("generated/{}.glb", out_name),
            preview_path: format!("generated/{}.png", out_name),
        },
        plan,
        rig,
        clips,
    };

    let res = crate::bridge::execute_rigged_character(&req)?;
    if res.status != "success" {
        return Err(
            res.error
                .map(|e| e.message)
                .unwrap_or_else(|| "Rigging execution failed".into()),
        );
    }

    export_check::validate_exports(&req.output_paths)?;
    let total_verts: usize = res.part_diagnostics.iter().map(|d| d.vertex_count).sum();
    let glb_kb = std::fs::metadata(&req.output_paths.glb_path)
        .map(|m| m.len() / 1024)
        .unwrap_or(0);

    println!(
        "Rigged 3D Character Validated | Archetype: {} | Build: {} | Speed: {:.2}x | SwingAmp: {:.2}x | Bones: {} | Verts: {} | GLB: {} KB | Time: {} ms",
        archetype_label,
        spec.build_idx,
        spec.speed_mult,
        spec.swing_amp,
        req.rig.bones.len(),
        total_verts,
        glb_kb,
        res.execution_ms
    );
    crate::compiler::editor::save_asset_state(
      out_name,
      &crate::compiler::editor::SavedAssetState::Character {
         prompt: prompt.into(),
         spec,
      },
    )?;
    Ok(())
}