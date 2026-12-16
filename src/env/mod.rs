pub mod layout;
pub mod modules;
pub mod neural;
pub mod world;

pub use layout::generate_environment_from_prompt;
pub use world::generate_living_world_from_prompt;