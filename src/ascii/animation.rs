use crate::GameError;

pub trait Animation {
    fn get_size(&self) -> (usize, usize);

    fn update_frame(&mut self);

    fn get_frame_number(&self) -> usize;

    fn set_frame_number(&mut self, frame: usize) -> Result<(), GameError>;

    fn get_frame(&self) -> &'static [&'static str];

    fn get_position_rel(&self) -> (usize, usize);

    fn set_position_rel(
        &mut self,
        x: usize,
        y: usize,
        max_x: usize,
        max_y: usize,
    ) -> Result<(), GameError>;

    fn change_animation(&mut self, id: usize) -> Result<(), GameError>;
}
