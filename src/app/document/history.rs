use super::{Document, Snapshot};

impl Document {
    pub(crate) fn push_undo(&mut self) {
        self.unsaved = true;
        self.undo_stack.push(Snapshot {
            layers: self.layers.clone(),
            active: self.active_layer,
            frames: self.frames,
            active_frame: self.active_frame,
            width: self.width,
            height: self.height,
            sel: self.sel,
            sel_buffer: self.sel_buffer.clone(),
            sel_buf_w: self.sel_buf_w,
            sel_buf_h: self.sel_buf_h,
            pasting: self.pasting,
        });
        self.redo_stack.clear();
        if self.undo_stack.len() > 50 {
            self.undo_stack.remove(0);
        }
    }

    pub(crate) fn undo(&mut self) {
        if let Some(state) = self.undo_stack.pop() {
            self.redo_stack.push(Snapshot {
                layers: self.layers.clone(),
                active: self.active_layer,
                frames: self.frames,
                active_frame: self.active_frame,
                width: self.width,
                height: self.height,
                sel: self.sel,
                sel_buffer: self.sel_buffer.clone(),
                sel_buf_w: self.sel_buf_w,
                sel_buf_h: self.sel_buf_h,
                pasting: self.pasting,
            });
            self.restore_snapshot(state);
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some(state) = self.redo_stack.pop() {
            self.undo_stack.push(Snapshot {
                layers: self.layers.clone(),
                active: self.active_layer,
                frames: self.frames,
                active_frame: self.active_frame,
                width: self.width,
                height: self.height,
                sel: self.sel,
                sel_buffer: self.sel_buffer.clone(),
                sel_buf_w: self.sel_buf_w,
                sel_buf_h: self.sel_buf_h,
                pasting: self.pasting,
            });
            self.restore_snapshot(state);
        }
    }

    fn restore_snapshot(&mut self, state: super::Snapshot) {
        self.width = state.width;
        self.height = state.height;
        self.frames = state.frames;
        self.active_frame = state.active_frame.min(state.frames.saturating_sub(1));
        self.layers = state.layers;
        self.active_layer = state.active.min(self.layers.len().saturating_sub(1));
        self.sel = state.sel;
        self.sel_buffer = state.sel_buffer;
        self.sel_buf_w = state.sel_buf_w;
        self.sel_buf_h = state.sel_buf_h;
        self.pasting = state.pasting;
        self.sel_tex = None;
        self.sel_move_origin = None;
        self.sel_move_current = None;
        self.sel_start = None;
        self.sel_end = None;
        self.tex = None;
        self.canvas_dirty = true;
    }
}
