use ash::vk;

use super::statics::StaticResources;

impl StaticResources {
    pub fn start_drawing_frame(&self) -> u32 {
        unsafe {
            // global lock
            self.virtual_device
                .wait_for_fences(&[self.in_flight], true, std::u64::MAX)
                .unwrap();
            self.virtual_device.reset_fences(&[self.in_flight]).unwrap();

            // get next image
            let (index, _) = self
                .swapchain_loader
                .acquire_next_image(
                    self.swapchain,
                    std::u64::MAX,
                    self.image_available,
                    vk::Fence::null(),
                )
                .unwrap();

            // delete old commands
            self.virtual_device
                .reset_command_buffer(self.command_buffer, vk::CommandBufferResetFlags::empty())
                .unwrap();

            // start writing new commands
            let begin_info = vk::CommandBufferBeginInfo {
                ..Default::default()
            };
            self.virtual_device
                .begin_command_buffer(self.command_buffer, &begin_info)
                .expect("Failed to begin command buffer");
            let begin_render_pass_info = vk::RenderPassBeginInfo {
                render_pass: self.render_pass,
                framebuffer: self.swapchain_framebuffers[index as usize],
                render_area: vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: self.swapchain_extent,
                },
                clear_value_count: 1,
                p_clear_values: &vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: [0.0, 0.0, 0.0, 1.0],
                    },
                },
                ..Default::default()
            };
            self.virtual_device.cmd_begin_render_pass(
                self.command_buffer,
                &begin_render_pass_info,
                vk::SubpassContents::INLINE,
            );
            return index;
        }
    }

    pub fn end_drawing_frame(&self, index: u32) {
        unsafe {
            self.virtual_device.cmd_end_render_pass(self.command_buffer);
            self.virtual_device
                .end_command_buffer(self.command_buffer)
                .expect("Failed to end command buffer");

            // submit commands to queue
            let wait_semaphores = [self.image_available];
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let signal_semaphores = [self.render_finished];
            let submit_info = vk::SubmitInfo {
                wait_semaphore_count: 1,
                p_wait_semaphores: wait_semaphores.as_ptr(),
                p_wait_dst_stage_mask: wait_stages.as_ptr(),
                command_buffer_count: 1,
                p_command_buffers: &self.command_buffer,
                signal_semaphore_count: 1,
                p_signal_semaphores: signal_semaphores.as_ptr(),
                ..Default::default()
            };
            self.virtual_device
                .queue_submit(self.queue, &[submit_info], self.in_flight)
                .expect("Failed to submit queue");

            // present the image
            let present_info = vk::PresentInfoKHR {
                wait_semaphore_count: 1,
                p_wait_semaphores: signal_semaphores.as_ptr(),
                swapchain_count: 1,
                p_swapchains: &self.swapchain,
                p_image_indices: &index,
                ..Default::default()
            };
            self.swapchain_loader
                .queue_present(self.queue, &present_info)
                .unwrap();
        }
    }
}
