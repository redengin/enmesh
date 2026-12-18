/// provide Page primitives
use crate::ux::pages::prelude::*;

use crate::state::BatteryState;

pub struct BatteryWidget {
    needs_refresh: bool,
    last_battery_state: BatteryState,
}
impl BatteryWidget {
    pub fn new() -> Self {
        Self {
            needs_refresh: true,
            last_battery_state: BatteryState::NotAvailable,
        }
    }
}
impl crate::ux::pages::View for BatteryWidget {
    fn refresh(
        &mut self,
        draw_target: &mut impl DrawTarget<Color = Rgb888>,
        theme: &crate::ux::themes::Theme,
        model: &crate::State,
    ) {
        // clear the area
        draw_target.clear(theme.background).ok();

        // draw the main part of battery icon
        let body_width = (draw_target.bounding_box().size.width * 90).div_ceil(100); // 90%
        let body = Rectangle {
            top_left: Point::zero(),
            size: Size::new(body_width, draw_target.bounding_box().size.height),
        };
        body.draw_styled(
            &PrimitiveStyleBuilder::new()
                .stroke_width(1)
                .stroke_color(theme.color)
                .build(),
            draw_target,
        )
        .ok();

        // draw the tip of the battery
        Rectangle {
            top_left: Point::new((body_width - 1) as i32, 0),
            size: Size {
                width: 3,
                height: (body.bounding_box().size.height * 40).div_ceil(100), // 40%
            },
        }
        .align_to(&body, horizontal::NoAlignment, vertical::Center)
        .draw_styled(
            &PrimitiveStyleBuilder::new()
                .stroke_width(1)
                .stroke_color(theme.color)
                .fill_color(theme.background)
                .build(),
            draw_target,
        )
        .ok();

        // draw the battery state inside the body
        Text::new(
            heapless::format!(4; "{}", &model.battery_state)
                .unwrap()
                .as_str(),
            Point::zero(),
            theme.small_style,
        )
        .align_to(&body, horizontal::Center, vertical::Center)
        .draw(draw_target)
        .ok();

        // memo state and mark as refreshed
        self.last_battery_state = model.battery_state;
        self.needs_refresh = false;
    }

    fn update(
        &mut self,
        draw_target: &mut impl DrawTarget<Color = Rgb888>,
        theme: &crate::ux::themes::Theme,
        model: &crate::State,
    ) -> bool {
        if self.needs_refresh || (model.battery_state != self.last_battery_state) {
            self.refresh(draw_target, theme, model);
            return true;
        }

        return false;
    }
}
