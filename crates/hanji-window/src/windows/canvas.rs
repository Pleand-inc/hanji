use windows_canvas::{CanvasCompositionExt, DrawingSession, GpuDevice, Result, is_device_lost};
use windows_composition::{
    CompositionDrawingSurface, CompositionGraphicsDevice, Compositor, DesktopWindowTarget,
    DispatcherQueueController, SpriteVisual,
};
use windows_window::Window;

use crate::extent::Extent;

const ONE_PIXEL: Extent = Extent {
    width: 1,
    height: 1,
};

pub struct Compositing {
    compositor: Compositor,
    _queue: DispatcherQueueController,
}

pub struct Canvas {
    surface: CompositionDrawingSurface,
    visual: SpriteVisual,
    graphics: CompositionGraphicsDevice,
    room: Extent,
    _shown_in: DesktopWindowTarget,
}

impl Compositing {
    pub fn on_this_thread() -> Result<Self> {
        let queue = DispatcherQueueController::create_on_current_thread()?;
        Ok(Self {
            compositor: Compositor::new()?,
            _queue: queue,
        })
    }

    pub fn canvas_over(&self, window: &Window) -> Result<Canvas> {
        let target = self
            .compositor
            .create_desktop_window_target(window, false)?;
        let graphics = GpuDevice::new_or_warp()?.create_graphics_device(&self.compositor)?;
        let room = ONE_PIXEL;
        let surface = graphics.create_drawing_surface(room.width.into(), room.height.into())?;
        let visual = self.compositor.create_sprite_visual();
        visual.set_size(room.width.into(), room.height.into());
        visual.set_brush(&self.compositor.create_surface_brush(&surface));
        target.set_root(&visual);
        Ok(Canvas {
            surface,
            visual,
            graphics,
            room,
            _shown_in: target,
        })
    }
}

impl Canvas {
    fn take_the_room(&mut self, room: Extent) -> Result<()> {
        let room = Extent {
            width: room.width.max(ONE_PIXEL.width),
            height: room.height.max(ONE_PIXEL.height),
        };
        if room != self.room {
            self.surface.resize(room.width.into(), room.height.into())?;
            self.visual.set_size(room.width.into(), room.height.into());
            self.room = room;
        }
        Ok(())
    }

    pub fn draw(
        &mut self,
        room: Extent,
        draw: impl FnOnce(&DrawingSession<'_>) -> Result<()>,
    ) -> Result<bool> {
        let drawn = self
            .take_the_room(room)
            .and_then(|()| self.surface.draw(draw));
        let is_lost = match &drawn {
            Ok(is_drawn) => !is_drawn,
            Err(cause) => is_device_lost(cause.code()),
        };
        if is_lost {
            GpuDevice::new_or_warp()?.replace_graphics_device(&self.graphics)?;
            return Ok(false);
        }
        drawn
    }
}
