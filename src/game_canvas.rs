use iced::{
    Theme, Color,
};
use iced::widget::canvas;
use iced::widget::canvas::{Frame, Path, Program, Stroke};
use iced::mouse;
use iced::Renderer;

pub struct GridCanvas<'a> {
    pub snakes: Vec<&'a Vec<(i32, i32)>>,
    pub apple: (i32, i32),
}

impl<Message> Program<Message, Theme, Renderer> for GridCanvas<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        let grid_size = 20;
        let square_size = 25.0;
        let grid_width = grid_size as f32 * square_size;
        let grid_height = grid_size as f32 * square_size;

        let offset_x = (bounds.width - grid_width) / 2.0;
        let offset_y = (bounds.height - grid_height) / 2.0;

        let border_thickness = 10.0;
        let border_rect = Path::rectangle(
            iced::Point::new(offset_x, offset_y),
            iced::Size::new(grid_width, grid_height),
        );

        let border_stroke = Stroke::default()
            .with_color(Color::from_rgb(0.6, 0.3, 0.1))
            .with_width(border_thickness);
        frame.stroke(&border_rect, border_stroke);

        // Draw the grid
        for row in 0..grid_size {
            for col in 0..grid_size {
                let x = offset_x + col as f32 * square_size;
                let y = offset_y + row as f32 * square_size;

                let square = Path::rectangle(
                    iced::Point::new(x, y),
                    iced::Size::new(square_size, square_size),
                );

                let color = Color::from_rgb(0.0, 0.5, 0.0);

                frame.fill(&square, color);
            }
        }

        // Draw the snake's body
        for (i, snake) in self.snakes.iter().enumerate() {
            let color = if i == 0 {
                Color::from_rgb(0.5, 0.0, 0.5)
            } else {
                Color::from_rgb(0.0, 0.5, 0.5)
            };

            for &(px, py) in snake.iter() {
                let x = offset_x + px as f32 * square_size;
                let y = offset_y + py as f32 * square_size;
                let body_square = Path::rectangle(
                    iced::Point::new(x, y),
                    iced::Size::new(square_size, square_size),
                );
                frame.fill(&body_square, color);
            }
        }

        // Draw the apple (as a round circle)
        let (ax, ay) = self.apple;
        let ax = offset_x + ax as f32 * square_size + square_size / 2.0;
        let ay = offset_y + ay as f32 * square_size + square_size / 2.0;
        let apple_radius = square_size / 2.0;
        let apple_circle = Path::circle(
            iced::Point::new(ax, ay),
            apple_radius,
        );
        frame.fill(&apple_circle, Color::from_rgb(1.0, 0.0, 0.0)); // red apple

        vec![frame.into_geometry()]
    }
}
