// SPDX-License-Identifier: GPL-3.0-or-later
//! Written by tools/bind.py out of the Vulkan SDK's vk.xml (Khronos, Apache-2.0 or MIT). Pointers inside structures are plain numbers.
#![allow(dead_code, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApplicationInfo { pub s_type: u32, pub p_next: u64, pub p_application_name: u64, pub application_version: u32, pub p_engine_name: u64, pub engine_version: u32, pub api_version: u32 }
impl Default for ApplicationInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 0; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub p_application_info: u64, pub enabled_layer_count: u32, pub pp_enabled_layer_names: u64, pub enabled_extension_count: u32, pub pp_enabled_extension_names: u64 }
impl Default for InstanceCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCallbacks { pub p_user_data: u64, pub pfn_allocation: u64, pub pfn_reallocation: u64, pub pfn_free: u64, pub pfn_internal_allocation: u64, pub pfn_internal_free: u64 }
impl Default for AllocationCallbacks { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceLimits { pub max_image_dimension1_d: u32, pub max_image_dimension2_d: u32, pub max_image_dimension3_d: u32, pub max_image_dimension_cube: u32, pub max_image_array_layers: u32, pub max_texel_buffer_elements: u32, pub max_uniform_buffer_range: u32, pub max_storage_buffer_range: u32, pub max_push_constants_size: u32, pub max_memory_allocation_count: u32, pub max_sampler_allocation_count: u32, pub buffer_image_granularity: u64, pub sparse_address_space_size: u64, pub max_bound_descriptor_sets: u32, pub max_per_stage_descriptor_samplers: u32, pub max_per_stage_descriptor_uniform_buffers: u32, pub max_per_stage_descriptor_storage_buffers: u32, pub max_per_stage_descriptor_sampled_images: u32, pub max_per_stage_descriptor_storage_images: u32, pub max_per_stage_descriptor_input_attachments: u32, pub max_per_stage_resources: u32, pub max_descriptor_set_samplers: u32, pub max_descriptor_set_uniform_buffers: u32, pub max_descriptor_set_uniform_buffers_dynamic: u32, pub max_descriptor_set_storage_buffers: u32, pub max_descriptor_set_storage_buffers_dynamic: u32, pub max_descriptor_set_sampled_images: u32, pub max_descriptor_set_storage_images: u32, pub max_descriptor_set_input_attachments: u32, pub max_vertex_input_attributes: u32, pub max_vertex_input_bindings: u32, pub max_vertex_input_attribute_offset: u32, pub max_vertex_input_binding_stride: u32, pub max_vertex_output_components: u32, pub max_tessellation_generation_level: u32, pub max_tessellation_patch_size: u32, pub max_tessellation_control_per_vertex_input_components: u32, pub max_tessellation_control_per_vertex_output_components: u32, pub max_tessellation_control_per_patch_output_components: u32, pub max_tessellation_control_total_output_components: u32, pub max_tessellation_evaluation_input_components: u32, pub max_tessellation_evaluation_output_components: u32, pub max_geometry_shader_invocations: u32, pub max_geometry_input_components: u32, pub max_geometry_output_components: u32, pub max_geometry_output_vertices: u32, pub max_geometry_total_output_components: u32, pub max_fragment_input_components: u32, pub max_fragment_output_attachments: u32, pub max_fragment_dual_src_attachments: u32, pub max_fragment_combined_output_resources: u32, pub max_compute_shared_memory_size: u32, pub max_compute_work_group_count: [u32; 3], pub max_compute_work_group_invocations: u32, pub max_compute_work_group_size: [u32; 3], pub sub_pixel_precision_bits: u32, pub sub_texel_precision_bits: u32, pub mipmap_precision_bits: u32, pub max_draw_indexed_index_value: u32, pub max_draw_indirect_count: u32, pub max_sampler_lod_bias: f32, pub max_sampler_anisotropy: f32, pub max_viewports: u32, pub max_viewport_dimensions: [u32; 2], pub viewport_bounds_range: [f32; 2], pub viewport_sub_pixel_bits: u32, pub min_memory_map_alignment: usize, pub min_texel_buffer_offset_alignment: u64, pub min_uniform_buffer_offset_alignment: u64, pub min_storage_buffer_offset_alignment: u64, pub min_texel_offset: i32, pub max_texel_offset: u32, pub min_texel_gather_offset: i32, pub max_texel_gather_offset: u32, pub min_interpolation_offset: f32, pub max_interpolation_offset: f32, pub sub_pixel_interpolation_offset_bits: u32, pub max_framebuffer_width: u32, pub max_framebuffer_height: u32, pub max_framebuffer_layers: u32, pub framebuffer_color_sample_counts: u32, pub framebuffer_depth_sample_counts: u32, pub framebuffer_stencil_sample_counts: u32, pub framebuffer_no_attachments_sample_counts: u32, pub max_color_attachments: u32, pub sampled_image_color_sample_counts: u32, pub sampled_image_integer_sample_counts: u32, pub sampled_image_depth_sample_counts: u32, pub sampled_image_stencil_sample_counts: u32, pub storage_image_sample_counts: u32, pub max_sample_mask_words: u32, pub timestamp_compute_and_graphics: u32, pub timestamp_period: f32, pub max_clip_distances: u32, pub max_cull_distances: u32, pub max_combined_clip_and_cull_distances: u32, pub discrete_queue_priorities: u32, pub point_size_range: [f32; 2], pub line_width_range: [f32; 2], pub point_size_granularity: f32, pub line_width_granularity: f32, pub strict_lines: u32, pub standard_sample_locations: u32, pub optimal_buffer_copy_offset_alignment: u64, pub optimal_buffer_copy_row_pitch_alignment: u64, pub non_coherent_atom_size: u64 }
impl Default for PhysicalDeviceLimits { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceSparseProperties { pub residency_standard2_dblock_shape: u32, pub residency_standard2_dmultisample_block_shape: u32, pub residency_standard3_dblock_shape: u32, pub residency_aligned_mip_size: u32, pub residency_non_resident_strict: u32 }
impl Default for PhysicalDeviceSparseProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceProperties { pub api_version: u32, pub driver_version: u32, pub vendor_id: u32, pub device_id: u32, pub device_type: u32, pub device_name: [u8; 256], pub pipeline_cache_uuid: [u8; 16], pub limits: PhysicalDeviceLimits, pub sparse_properties: PhysicalDeviceSparseProperties }
impl Default for PhysicalDeviceProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceFeatures { pub robust_buffer_access: u32, pub full_draw_index_uint32: u32, pub image_cube_array: u32, pub independent_blend: u32, pub geometry_shader: u32, pub tessellation_shader: u32, pub sample_rate_shading: u32, pub dual_src_blend: u32, pub logic_op: u32, pub multi_draw_indirect: u32, pub draw_indirect_first_instance: u32, pub depth_clamp: u32, pub depth_bias_clamp: u32, pub fill_mode_non_solid: u32, pub depth_bounds: u32, pub wide_lines: u32, pub large_points: u32, pub alpha_to_one: u32, pub multi_viewport: u32, pub sampler_anisotropy: u32, pub texture_compression_etc2: u32, pub texture_compression_astc_ldr: u32, pub texture_compression_bc: u32, pub occlusion_query_precise: u32, pub pipeline_statistics_query: u32, pub vertex_pipeline_stores_and_atomics: u32, pub fragment_stores_and_atomics: u32, pub shader_tessellation_and_geometry_point_size: u32, pub shader_image_gather_extended: u32, pub shader_storage_image_extended_formats: u32, pub shader_storage_image_multisample: u32, pub shader_storage_image_read_without_format: u32, pub shader_storage_image_write_without_format: u32, pub shader_uniform_buffer_array_dynamic_indexing: u32, pub shader_sampled_image_array_dynamic_indexing: u32, pub shader_storage_buffer_array_dynamic_indexing: u32, pub shader_storage_image_array_dynamic_indexing: u32, pub shader_clip_distance: u32, pub shader_cull_distance: u32, pub shader_float64: u32, pub shader_int64: u32, pub shader_int16: u32, pub shader_resource_residency: u32, pub shader_resource_min_lod: u32, pub sparse_binding: u32, pub sparse_residency_buffer: u32, pub sparse_residency_image2_d: u32, pub sparse_residency_image3_d: u32, pub sparse_residency2_samples: u32, pub sparse_residency4_samples: u32, pub sparse_residency8_samples: u32, pub sparse_residency16_samples: u32, pub sparse_residency_aliased: u32, pub variable_multisample_rate: u32, pub inherited_queries: u32 }
impl Default for PhysicalDeviceFeatures { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryType { pub property_flags: u32, pub heap_index: u32 }
impl Default for MemoryType { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryHeap { pub size: u64, pub flags: u32 }
impl Default for MemoryHeap { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceMemoryProperties { pub memory_type_count: u32, pub memory_types: [MemoryType; 32], pub memory_heap_count: u32, pub memory_heaps: [MemoryHeap; 16] }
impl Default for PhysicalDeviceMemoryProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceMemoryProperties2 { pub s_type: u32, pub p_next: u64, pub memory_properties: PhysicalDeviceMemoryProperties }
impl Default for PhysicalDeviceMemoryProperties2 { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000059006; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extent3D { pub width: u32, pub height: u32, pub depth: u32 }
impl Default for Extent3D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueueFamilyProperties { pub queue_flags: u32, pub queue_count: u32, pub timestamp_valid_bits: u32, pub min_image_transfer_granularity: Extent3D }
impl Default for QueueFamilyProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceQueueCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub queue_family_index: u32, pub queue_count: u32, pub p_queue_priorities: u64 }
impl Default for DeviceQueueCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 2; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub queue_create_info_count: u32, pub p_queue_create_infos: u64, pub enabled_layer_count: u32, pub pp_enabled_layer_names: u64, pub enabled_extension_count: u32, pub pp_enabled_extension_names: u64, pub p_enabled_features: u64 }
impl Default for DeviceCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 3; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocateInfo { pub s_type: u32, pub p_next: u64, pub allocation_size: u64, pub memory_type_index: u32 }
impl Default for MemoryAllocateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 5; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub size: u64, pub usage: u32, pub sharing_mode: u32, pub queue_family_index_count: u32, pub p_queue_family_indices: u64 }
impl Default for BufferCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 12; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRequirements { pub size: u64, pub alignment: u64, pub memory_type_bits: u32 }
impl Default for MemoryRequirements { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferDeviceAddressInfo { pub s_type: u32, pub p_next: u64, pub buffer: u64 }
impl Default for BufferDeviceAddressInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000244001; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub image_type: u32, pub format: u32, pub extent: Extent3D, pub mip_levels: u32, pub array_layers: u32, pub samples: u32, pub tiling: u32, pub usage: u32, pub sharing_mode: u32, pub queue_family_index_count: u32, pub p_queue_family_indices: u64, pub initial_layout: u32 }
impl Default for ImageCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 14; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentMapping { pub r: u32, pub g: u32, pub b: u32, pub a: u32 }
impl Default for ComponentMapping { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageSubresourceRange { pub aspect_mask: u32, pub base_mip_level: u32, pub level_count: u32, pub base_array_layer: u32, pub layer_count: u32 }
impl Default for ImageSubresourceRange { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageViewCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub image: u64, pub view_type: u32, pub format: u32, pub components: ComponentMapping, pub subresource_range: ImageSubresourceRange }
impl Default for ImageViewCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 15; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub mag_filter: u32, pub min_filter: u32, pub mipmap_mode: u32, pub address_mode_u: u32, pub address_mode_v: u32, pub address_mode_w: u32, pub mip_lod_bias: f32, pub anisotropy_enable: u32, pub max_anisotropy: f32, pub compare_enable: u32, pub compare_op: u32, pub min_lod: f32, pub max_lod: f32, pub border_color: u32, pub unnormalized_coordinates: u32 }
impl Default for SamplerCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 31; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorSetLayoutBinding { pub binding: u32, pub descriptor_type: u32, pub descriptor_count: u32, pub stage_flags: u32, pub p_immutable_samplers: u64 }
impl Default for DescriptorSetLayoutBinding { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorSetLayoutCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub binding_count: u32, pub p_bindings: u64 }
impl Default for DescriptorSetLayoutCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 32; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorPoolSize { pub type_: u32, pub descriptor_count: u32 }
impl Default for DescriptorPoolSize { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorPoolCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub max_sets: u32, pub pool_size_count: u32, pub p_pool_sizes: u64 }
impl Default for DescriptorPoolCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 33; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorSetAllocateInfo { pub s_type: u32, pub p_next: u64, pub descriptor_pool: u64, pub descriptor_set_count: u32, pub p_set_layouts: u64 }
impl Default for DescriptorSetAllocateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 34; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorImageInfo { pub sampler: u64, pub image_view: u64, pub image_layout: u32 }
impl Default for DescriptorImageInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorBufferInfo { pub buffer: u64, pub offset: u64, pub range: u64 }
impl Default for DescriptorBufferInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteDescriptorSet { pub s_type: u32, pub p_next: u64, pub dst_set: u64, pub dst_binding: u32, pub dst_array_element: u32, pub descriptor_count: u32, pub descriptor_type: u32, pub p_image_info: u64, pub p_buffer_info: u64, pub p_texel_buffer_view: u64 }
impl Default for WriteDescriptorSet { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 35; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDescriptorSet { pub s_type: u32, pub p_next: u64, pub src_set: u64, pub src_binding: u32, pub src_array_element: u32, pub dst_set: u64, pub dst_binding: u32, pub dst_array_element: u32, pub descriptor_count: u32 }
impl Default for CopyDescriptorSet { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 36; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushConstantRange { pub stage_flags: u32, pub offset: u32, pub size: u32 }
impl Default for PushConstantRange { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineLayoutCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub set_layout_count: u32, pub p_set_layouts: u64, pub push_constant_range_count: u32, pub p_push_constant_ranges: u64 }
impl Default for PipelineLayoutCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 30; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShaderModuleCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub code_size: usize, pub p_code: u64 }
impl Default for ShaderModuleCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 16; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationMapEntry { pub constant_id: u32, pub offset: u32, pub size: usize }
impl Default for SpecializationMapEntry { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationInfo { pub map_entry_count: u32, pub p_map_entries: u64, pub data_size: usize, pub p_data: u64 }
impl Default for SpecializationInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineShaderStageCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub stage: u32, pub module: u64, pub p_name: u64, pub p_specialization_info: u64 }
impl Default for PipelineShaderStageCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 18; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VertexInputBindingDescription { pub binding: u32, pub stride: u32, pub input_rate: u32 }
impl Default for VertexInputBindingDescription { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VertexInputAttributeDescription { pub location: u32, pub binding: u32, pub format: u32, pub offset: u32 }
impl Default for VertexInputAttributeDescription { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineVertexInputStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub vertex_binding_description_count: u32, pub p_vertex_binding_descriptions: u64, pub vertex_attribute_description_count: u32, pub p_vertex_attribute_descriptions: u64 }
impl Default for PipelineVertexInputStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 19; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineInputAssemblyStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub topology: u32, pub primitive_restart_enable: u32 }
impl Default for PipelineInputAssemblyStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 20; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineTessellationStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub patch_control_points: u32 }
impl Default for PipelineTessellationStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 21; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Viewport { pub x: f32, pub y: f32, pub width: f32, pub height: f32, pub min_depth: f32, pub max_depth: f32 }
impl Default for Viewport { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Offset2D { pub x: i32, pub y: i32 }
impl Default for Offset2D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extent2D { pub width: u32, pub height: u32 }
impl Default for Extent2D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect2D { pub offset: Offset2D, pub extent: Extent2D }
impl Default for Rect2D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineViewportStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub viewport_count: u32, pub p_viewports: u64, pub scissor_count: u32, pub p_scissors: u64 }
impl Default for PipelineViewportStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 22; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineRasterizationStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub depth_clamp_enable: u32, pub rasterizer_discard_enable: u32, pub polygon_mode: u32, pub cull_mode: u32, pub front_face: u32, pub depth_bias_enable: u32, pub depth_bias_constant_factor: f32, pub depth_bias_clamp: f32, pub depth_bias_slope_factor: f32, pub line_width: f32 }
impl Default for PipelineRasterizationStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 23; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineMultisampleStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub rasterization_samples: u32, pub sample_shading_enable: u32, pub min_sample_shading: f32, pub p_sample_mask: u64, pub alpha_to_coverage_enable: u32, pub alpha_to_one_enable: u32 }
impl Default for PipelineMultisampleStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 24; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StencilOpState { pub fail_op: u32, pub pass_op: u32, pub depth_fail_op: u32, pub compare_op: u32, pub compare_mask: u32, pub write_mask: u32, pub reference: u32 }
impl Default for StencilOpState { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineDepthStencilStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub depth_test_enable: u32, pub depth_write_enable: u32, pub depth_compare_op: u32, pub depth_bounds_test_enable: u32, pub stencil_test_enable: u32, pub front: StencilOpState, pub back: StencilOpState, pub min_depth_bounds: f32, pub max_depth_bounds: f32 }
impl Default for PipelineDepthStencilStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 25; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineColorBlendAttachmentState { pub blend_enable: u32, pub src_color_blend_factor: u32, pub dst_color_blend_factor: u32, pub color_blend_op: u32, pub src_alpha_blend_factor: u32, pub dst_alpha_blend_factor: u32, pub alpha_blend_op: u32, pub color_write_mask: u32 }
impl Default for PipelineColorBlendAttachmentState { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineColorBlendStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub logic_op_enable: u32, pub logic_op: u32, pub attachment_count: u32, pub p_attachments: u64, pub blend_constants: [f32; 4] }
impl Default for PipelineColorBlendStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 26; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineDynamicStateCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub dynamic_state_count: u32, pub p_dynamic_states: u64 }
impl Default for PipelineDynamicStateCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 27; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphicsPipelineCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub stage_count: u32, pub p_stages: u64, pub p_vertex_input_state: u64, pub p_input_assembly_state: u64, pub p_tessellation_state: u64, pub p_viewport_state: u64, pub p_rasterization_state: u64, pub p_multisample_state: u64, pub p_depth_stencil_state: u64, pub p_color_blend_state: u64, pub p_dynamic_state: u64, pub layout: u64, pub render_pass: u64, pub subpass: u32, pub base_pipeline_handle: u64, pub base_pipeline_index: i32 }
impl Default for GraphicsPipelineCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 28; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputePipelineCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub stage: PipelineShaderStageCreateInfo, pub layout: u64, pub base_pipeline_handle: u64, pub base_pipeline_index: i32 }
impl Default for ComputePipelineCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 29; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCacheCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub initial_data_size: usize, pub p_initial_data: u64 }
impl Default for PipelineCacheCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 17; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandPoolCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub queue_family_index: u32 }
impl Default for CommandPoolCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 39; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandBufferAllocateInfo { pub s_type: u32, pub p_next: u64, pub command_pool: u64, pub level: u32, pub command_buffer_count: u32 }
impl Default for CommandBufferAllocateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 40; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandBufferInheritanceInfo { pub s_type: u32, pub p_next: u64, pub render_pass: u64, pub subpass: u32, pub framebuffer: u64, pub occlusion_query_enable: u32, pub query_flags: u32, pub pipeline_statistics: u32 }
impl Default for CommandBufferInheritanceInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 41; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandBufferBeginInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub p_inheritance_info: u64 }
impl Default for CommandBufferBeginInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 42; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryPoolCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub query_type: u32, pub query_count: u32, pub pipeline_statistics: u32 }
impl Default for QueryPoolCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 11; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreSubmitInfo { pub s_type: u32, pub p_next: u64, pub semaphore: u64, pub value: u64, pub stage_mask: u64, pub device_index: u32 }
impl Default for SemaphoreSubmitInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000314005; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandBufferSubmitInfo { pub s_type: u32, pub p_next: u64, pub command_buffer: u64, pub device_mask: u32 }
impl Default for CommandBufferSubmitInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000314006; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubmitInfo2 { pub s_type: u32, pub p_next: u64, pub flags: u32, pub wait_semaphore_info_count: u32, pub p_wait_semaphore_infos: u64, pub command_buffer_info_count: u32, pub p_command_buffer_infos: u64, pub signal_semaphore_info_count: u32, pub p_signal_semaphore_infos: u64 }
impl Default for SubmitInfo2 { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000314004; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseMemoryBind { pub resource_offset: u64, pub size: u64, pub memory: u64, pub memory_offset: u64, pub flags: u32 }
impl Default for SparseMemoryBind { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBufferMemoryBindInfo { pub buffer: u64, pub bind_count: u32, pub p_binds: u64 }
impl Default for SparseBufferMemoryBindInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseImageOpaqueMemoryBindInfo { pub image: u64, pub bind_count: u32, pub p_binds: u64 }
impl Default for SparseImageOpaqueMemoryBindInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageSubresource { pub aspect_mask: u32, pub mip_level: u32, pub array_layer: u32 }
impl Default for ImageSubresource { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Offset3D { pub x: i32, pub y: i32, pub z: i32 }
impl Default for Offset3D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseImageMemoryBind { pub subresource: ImageSubresource, pub offset: Offset3D, pub extent: Extent3D, pub memory: u64, pub memory_offset: u64, pub flags: u32 }
impl Default for SparseImageMemoryBind { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseImageMemoryBindInfo { pub image: u64, pub bind_count: u32, pub p_binds: u64 }
impl Default for SparseImageMemoryBindInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindSparseInfo { pub s_type: u32, pub p_next: u64, pub wait_semaphore_count: u32, pub p_wait_semaphores: u64, pub buffer_bind_count: u32, pub p_buffer_binds: u64, pub image_opaque_bind_count: u32, pub p_image_opaque_binds: u64, pub image_bind_count: u32, pub p_image_binds: u64, pub signal_semaphore_count: u32, pub p_signal_semaphores: u64 }
impl Default for BindSparseInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 7; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FenceCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32 }
impl Default for FenceCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 8; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreCreateInfo { pub s_type: u32, pub p_next: u64, pub flags: u32 }
impl Default for SemaphoreCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 9; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub union ClearColorValue { pub float32: [f32; 4], pub int32: [i32; 4], pub uint32: [u32; 4] }
impl Default for ClearColorValue { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearDepthStencilValue { pub depth: f32, pub stencil: u32 }
impl Default for ClearDepthStencilValue { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub union ClearValue { pub color: ClearColorValue, pub depth_stencil: ClearDepthStencilValue }
impl Default for ClearValue { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RenderingAttachmentInfo { pub s_type: u32, pub p_next: u64, pub image_view: u64, pub image_layout: u32, pub resolve_mode: u32, pub resolve_image_view: u64, pub resolve_image_layout: u32, pub load_op: u32, pub store_op: u32, pub clear_value: ClearValue }
impl Default for RenderingAttachmentInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000044001; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RenderingInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub render_area: Rect2D, pub layer_count: u32, pub view_mask: u32, pub color_attachment_count: u32, pub p_color_attachments: u64, pub p_depth_attachment: u64, pub p_stencil_attachment: u64 }
impl Default for RenderingInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000044000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBarrier2 { pub s_type: u32, pub p_next: u64, pub src_stage_mask: u64, pub src_access_mask: u64, pub dst_stage_mask: u64, pub dst_access_mask: u64 }
impl Default for MemoryBarrier2 { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000314000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferMemoryBarrier2 { pub s_type: u32, pub p_next: u64, pub src_stage_mask: u64, pub src_access_mask: u64, pub dst_stage_mask: u64, pub dst_access_mask: u64, pub src_queue_family_index: u32, pub dst_queue_family_index: u32, pub buffer: u64, pub offset: u64, pub size: u64 }
impl Default for BufferMemoryBarrier2 { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000314001; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageMemoryBarrier2 { pub s_type: u32, pub p_next: u64, pub src_stage_mask: u64, pub src_access_mask: u64, pub dst_stage_mask: u64, pub dst_access_mask: u64, pub old_layout: u32, pub new_layout: u32, pub src_queue_family_index: u32, pub dst_queue_family_index: u32, pub image: u64, pub subresource_range: ImageSubresourceRange }
impl Default for ImageMemoryBarrier2 { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000314002; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DependencyInfo { pub s_type: u32, pub p_next: u64, pub dependency_flags: u32, pub memory_barrier_count: u32, pub p_memory_barriers: u64, pub buffer_memory_barrier_count: u32, pub p_buffer_memory_barriers: u64, pub image_memory_barrier_count: u32, pub p_image_memory_barriers: u64 }
impl Default for DependencyInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000314003; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferCopy { pub src_offset: u64, pub dst_offset: u64, pub size: u64 }
impl Default for BufferCopy { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageSubresourceLayers { pub aspect_mask: u32, pub mip_level: u32, pub base_array_layer: u32, pub layer_count: u32 }
impl Default for ImageSubresourceLayers { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageCopy { pub src_subresource: ImageSubresourceLayers, pub src_offset: Offset3D, pub dst_subresource: ImageSubresourceLayers, pub dst_offset: Offset3D, pub extent: Extent3D }
impl Default for ImageCopy { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferImageCopy { pub buffer_offset: u64, pub buffer_row_length: u32, pub buffer_image_height: u32, pub image_subresource: ImageSubresourceLayers, pub image_offset: Offset3D, pub image_extent: Extent3D }
impl Default for BufferImageCopy { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageBlit { pub src_subresource: ImageSubresourceLayers, pub src_offsets: [Offset3D; 2], pub dst_subresource: ImageSubresourceLayers, pub dst_offsets: [Offset3D; 2] }
impl Default for ImageBlit { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryHostPointerPropertiesEXT { pub s_type: u32, pub p_next: u64, pub memory_type_bits: u32 }
impl Default for MemoryHostPointerPropertiesEXT { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000178001; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Win32SurfaceCreateInfoKHR { pub s_type: u32, pub p_next: u64, pub flags: u32, pub hinstance: u64, pub hwnd: u64 }
impl Default for Win32SurfaceCreateInfoKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000009000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SurfaceCapabilitiesKHR { pub min_image_count: u32, pub max_image_count: u32, pub current_extent: Extent2D, pub min_image_extent: Extent2D, pub max_image_extent: Extent2D, pub max_image_array_layers: u32, pub supported_transforms: u32, pub current_transform: u32, pub supported_composite_alpha: u32, pub supported_usage_flags: u32 }
impl Default for SurfaceCapabilitiesKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SurfaceFormatKHR { pub format: u32, pub color_space: u32 }
impl Default for SurfaceFormatKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwapchainCreateInfoKHR { pub s_type: u32, pub p_next: u64, pub flags: u32, pub surface: u64, pub min_image_count: u32, pub image_format: u32, pub image_color_space: u32, pub image_extent: Extent2D, pub image_array_layers: u32, pub image_usage: u32, pub image_sharing_mode: u32, pub queue_family_index_count: u32, pub p_queue_family_indices: u64, pub pre_transform: u32, pub composite_alpha: u32, pub present_mode: u32, pub clipped: u32, pub old_swapchain: u64 }
impl Default for SwapchainCreateInfoKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000001000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PresentInfoKHR { pub s_type: u32, pub p_next: u64, pub wait_semaphore_count: u32, pub p_wait_semaphores: u64, pub swapchain_count: u32, pub p_swapchains: u64, pub p_image_indices: u64, pub p_results: u64 }
impl Default for PresentInfoKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000001001; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureCreateInfoKHR { pub s_type: u32, pub p_next: u64, pub create_flags: u32, pub buffer: u64, pub offset: u64, pub size: u64, pub type_: u32, pub device_address: u64 }
impl Default for AccelerationStructureCreateInfoKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150017; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub union DeviceOrHostAddressConstKHR { pub device_address: u64, pub host_address: u64 }
impl Default for DeviceOrHostAddressConstKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureGeometryTrianglesDataKHR { pub s_type: u32, pub p_next: u64, pub vertex_format: u32, pub vertex_data: DeviceOrHostAddressConstKHR, pub vertex_stride: u64, pub max_vertex: u32, pub index_type: u32, pub index_data: DeviceOrHostAddressConstKHR, pub transform_data: DeviceOrHostAddressConstKHR }
impl Default for AccelerationStructureGeometryTrianglesDataKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150005; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureGeometryAabbsDataKHR { pub s_type: u32, pub p_next: u64, pub data: DeviceOrHostAddressConstKHR, pub stride: u64 }
impl Default for AccelerationStructureGeometryAabbsDataKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150003; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureGeometryInstancesDataKHR { pub s_type: u32, pub p_next: u64, pub array_of_pointers: u32, pub data: DeviceOrHostAddressConstKHR }
impl Default for AccelerationStructureGeometryInstancesDataKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150004; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub union AccelerationStructureGeometryDataKHR { pub triangles: AccelerationStructureGeometryTrianglesDataKHR, pub aabbs: AccelerationStructureGeometryAabbsDataKHR, pub instances: AccelerationStructureGeometryInstancesDataKHR }
impl Default for AccelerationStructureGeometryDataKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureGeometryKHR { pub s_type: u32, pub p_next: u64, pub geometry_type: u32, pub geometry: AccelerationStructureGeometryDataKHR, pub flags: u32 }
impl Default for AccelerationStructureGeometryKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150006; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub union DeviceOrHostAddressKHR { pub device_address: u64, pub host_address: u64 }
impl Default for DeviceOrHostAddressKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureBuildGeometryInfoKHR { pub s_type: u32, pub p_next: u64, pub type_: u32, pub flags: u32, pub mode: u32, pub src_acceleration_structure: u64, pub dst_acceleration_structure: u64, pub geometry_count: u32, pub p_geometries: u64, pub pp_geometries: u64, pub scratch_data: DeviceOrHostAddressKHR }
impl Default for AccelerationStructureBuildGeometryInfoKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureBuildSizesInfoKHR { pub s_type: u32, pub p_next: u64, pub acceleration_structure_size: u64, pub update_scratch_size: u64, pub build_scratch_size: u64 }
impl Default for AccelerationStructureBuildSizesInfoKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150020; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureBuildRangeInfoKHR { pub primitive_count: u32, pub primitive_offset: u32, pub first_vertex: u32, pub transform_offset: u32 }
impl Default for AccelerationStructureBuildRangeInfoKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccelerationStructureDeviceAddressInfoKHR { pub s_type: u32, pub p_next: u64, pub acceleration_structure: u64 }
impl Default for AccelerationStructureDeviceAddressInfoKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150002; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceAccelerationStructureFeaturesKHR { pub s_type: u32, pub p_next: u64, pub acceleration_structure: u32, pub acceleration_structure_capture_replay: u32, pub acceleration_structure_indirect_build: u32, pub acceleration_structure_host_commands: u32, pub descriptor_binding_acceleration_structure_update_after_bind: u32 }
impl Default for PhysicalDeviceAccelerationStructureFeaturesKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000150013; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceRayQueryFeaturesKHR { pub s_type: u32, pub p_next: u64, pub ray_query: u32 }
impl Default for PhysicalDeviceRayQueryFeaturesKHR { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000348013; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceFeatures2 { pub s_type: u32, pub p_next: u64, pub features: PhysicalDeviceFeatures }
impl Default for PhysicalDeviceFeatures2 { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000059000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceVulkan11Features { pub s_type: u32, pub p_next: u64, pub storage_buffer16_bit_access: u32, pub uniform_and_storage_buffer16_bit_access: u32, pub storage_push_constant16: u32, pub storage_input_output16: u32, pub multiview: u32, pub multiview_geometry_shader: u32, pub multiview_tessellation_shader: u32, pub variable_pointers_storage_buffer: u32, pub variable_pointers: u32, pub protected_memory: u32, pub sampler_ycbcr_conversion: u32, pub shader_draw_parameters: u32 }
impl Default for PhysicalDeviceVulkan11Features { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 49; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceVulkan12Features { pub s_type: u32, pub p_next: u64, pub sampler_mirror_clamp_to_edge: u32, pub draw_indirect_count: u32, pub storage_buffer8_bit_access: u32, pub uniform_and_storage_buffer8_bit_access: u32, pub storage_push_constant8: u32, pub shader_buffer_int64_atomics: u32, pub shader_shared_int64_atomics: u32, pub shader_float16: u32, pub shader_int8: u32, pub descriptor_indexing: u32, pub shader_input_attachment_array_dynamic_indexing: u32, pub shader_uniform_texel_buffer_array_dynamic_indexing: u32, pub shader_storage_texel_buffer_array_dynamic_indexing: u32, pub shader_uniform_buffer_array_non_uniform_indexing: u32, pub shader_sampled_image_array_non_uniform_indexing: u32, pub shader_storage_buffer_array_non_uniform_indexing: u32, pub shader_storage_image_array_non_uniform_indexing: u32, pub shader_input_attachment_array_non_uniform_indexing: u32, pub shader_uniform_texel_buffer_array_non_uniform_indexing: u32, pub shader_storage_texel_buffer_array_non_uniform_indexing: u32, pub descriptor_binding_uniform_buffer_update_after_bind: u32, pub descriptor_binding_sampled_image_update_after_bind: u32, pub descriptor_binding_storage_image_update_after_bind: u32, pub descriptor_binding_storage_buffer_update_after_bind: u32, pub descriptor_binding_uniform_texel_buffer_update_after_bind: u32, pub descriptor_binding_storage_texel_buffer_update_after_bind: u32, pub descriptor_binding_update_unused_while_pending: u32, pub descriptor_binding_partially_bound: u32, pub descriptor_binding_variable_descriptor_count: u32, pub runtime_descriptor_array: u32, pub sampler_filter_minmax: u32, pub scalar_block_layout: u32, pub imageless_framebuffer: u32, pub uniform_buffer_standard_layout: u32, pub shader_subgroup_extended_types: u32, pub separate_depth_stencil_layouts: u32, pub host_query_reset: u32, pub timeline_semaphore: u32, pub buffer_device_address: u32, pub buffer_device_address_capture_replay: u32, pub buffer_device_address_multi_device: u32, pub vulkan_memory_model: u32, pub vulkan_memory_model_device_scope: u32, pub vulkan_memory_model_availability_visibility_chains: u32, pub shader_output_viewport_index: u32, pub shader_output_layer: u32, pub subgroup_broadcast_dynamic_id: u32 }
impl Default for PhysicalDeviceVulkan12Features { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 51; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceVulkan13Features { pub s_type: u32, pub p_next: u64, pub robust_image_access: u32, pub inline_uniform_block: u32, pub descriptor_binding_inline_uniform_block_update_after_bind: u32, pub pipeline_creation_cache_control: u32, pub private_data: u32, pub shader_demote_to_helper_invocation: u32, pub shader_terminate_invocation: u32, pub subgroup_size_control: u32, pub compute_full_subgroups: u32, pub synchronization2: u32, pub texture_compression_astc_hdr: u32, pub shader_zero_initialize_workgroup_memory: u32, pub dynamic_rendering: u32, pub shader_integer_dot_product: u32, pub maintenance4: u32 }
impl Default for PhysicalDeviceVulkan13Features { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 53; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportMemoryHostPointerInfoEXT { pub s_type: u32, pub p_next: u64, pub handle_type: u32, pub p_host_pointer: u64 }
impl Default for ImportMemoryHostPointerInfoEXT { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000178000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocateFlagsInfo { pub s_type: u32, pub p_next: u64, pub flags: u32, pub device_mask: u32 }
impl Default for MemoryAllocateFlagsInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000060000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMemoryBufferCreateInfo { pub s_type: u32, pub p_next: u64, pub handle_types: u32 }
impl Default for ExternalMemoryBufferCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000072000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineRenderingCreateInfo { pub s_type: u32, pub p_next: u64, pub view_mask: u32, pub color_attachment_count: u32, pub p_color_attachment_formats: u64, pub depth_attachment_format: u32, pub stencil_attachment_format: u32 }
impl Default for PipelineRenderingCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000044002; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorSetLayoutBindingFlagsCreateInfo { pub s_type: u32, pub p_next: u64, pub binding_count: u32, pub p_binding_flags: u64 }
impl Default for DescriptorSetLayoutBindingFlagsCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000161000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerCustomBorderColorCreateInfoEXT { pub s_type: u32, pub p_next: u64, pub custom_border_color: ClearColorValue, pub format: u32 }
impl Default for SamplerCustomBorderColorCreateInfoEXT { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000287000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceCustomBorderColorFeaturesEXT { pub s_type: u32, pub p_next: u64, pub custom_border_colors: u32, pub custom_border_color_without_format: u32 }
impl Default for PhysicalDeviceCustomBorderColorFeaturesEXT { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000287002; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhysicalDeviceMemoryBudgetPropertiesEXT { pub s_type: u32, pub p_next: u64, pub heap_budget: [u64; 16], pub heap_usage: [u64; 16] }
impl Default for PhysicalDeviceMemoryBudgetPropertiesEXT { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000237000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreTypeCreateInfo { pub s_type: u32, pub p_next: u64, pub semaphore_type: u32, pub initial_value: u64 }
impl Default for SemaphoreTypeCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000207002; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimelineSemaphoreSubmitInfo { pub s_type: u32, pub p_next: u64, pub wait_semaphore_value_count: u32, pub p_wait_semaphore_values: u64, pub signal_semaphore_value_count: u32, pub p_signal_semaphore_values: u64 }
impl Default for TimelineSemaphoreSubmitInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000207003; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageFormatListCreateInfo { pub s_type: u32, pub p_next: u64, pub view_format_count: u32, pub p_view_formats: u64 }
impl Default for ImageFormatListCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000147000; s } }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageViewUsageCreateInfo { pub s_type: u32, pub p_next: u64, pub usage: u32 }
impl Default for ImageViewUsageCreateInfo { fn default() -> Self { let mut s: Self = unsafe { std::mem::zeroed() }; s.s_type = 1000117002; s } }
pub const ACCELERATION_STRUCTURE_BUILD_TYPE_HOST_KHR: u32 = 0;
pub const ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR: u32 = 1;
pub const ACCELERATION_STRUCTURE_BUILD_TYPE_HOST_OR_DEVICE_KHR: u32 = 2;
pub const ACCELERATION_STRUCTURE_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT_KHR: u32 = 1;
pub const ACCELERATION_STRUCTURE_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT: u32 = 8;
pub const ACCELERATION_STRUCTURE_CREATE_MOTION_BIT_NV: u32 = 4;
pub const ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR: u32 = 0;
pub const ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR: u32 = 1;
pub const ACCELERATION_STRUCTURE_TYPE_GENERIC_KHR: u32 = 2;
pub const ACCELERATION_STRUCTURE_TYPE_OPACITY_MICROMAP_KHR: u32 = 1000623000;
pub const ACCESS_2_NONE: u64 = 0;
pub const ACCESS_2_INDIRECT_COMMAND_READ_BIT: u64 = 1;
pub const ACCESS_2_INDEX_READ_BIT: u64 = 2;
pub const ACCESS_2_VERTEX_ATTRIBUTE_READ_BIT: u64 = 4;
pub const ACCESS_2_UNIFORM_READ_BIT: u64 = 8;
pub const ACCESS_2_INPUT_ATTACHMENT_READ_BIT: u64 = 16;
pub const ACCESS_2_SHADER_READ_BIT: u64 = 32;
pub const ACCESS_2_SHADER_WRITE_BIT: u64 = 64;
pub const ACCESS_2_COLOR_ATTACHMENT_READ_BIT: u64 = 128;
pub const ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT: u64 = 256;
pub const ACCESS_2_DEPTH_STENCIL_ATTACHMENT_READ_BIT: u64 = 512;
pub const ACCESS_2_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT: u64 = 1024;
pub const ACCESS_2_TRANSFER_READ_BIT: u64 = 2048;
pub const ACCESS_2_TRANSFER_WRITE_BIT: u64 = 4096;
pub const ACCESS_2_HOST_READ_BIT: u64 = 8192;
pub const ACCESS_2_HOST_WRITE_BIT: u64 = 16384;
pub const ACCESS_2_MEMORY_READ_BIT: u64 = 32768;
pub const ACCESS_2_MEMORY_WRITE_BIT: u64 = 65536;
pub const ACCESS_2_SHADER_SAMPLED_READ_BIT: u64 = 4294967296;
pub const ACCESS_2_SHADER_STORAGE_READ_BIT: u64 = 8589934592;
pub const ACCESS_2_SHADER_STORAGE_WRITE_BIT: u64 = 17179869184;
pub const ACCESS_2_VIDEO_DECODE_READ_BIT_KHR: u64 = 34359738368;
pub const ACCESS_2_VIDEO_DECODE_WRITE_BIT_KHR: u64 = 68719476736;
pub const ACCESS_2_SAMPLER_HEAP_READ_BIT_EXT: u64 = 144115188075855872;
pub const ACCESS_2_RESOURCE_HEAP_READ_BIT_EXT: u64 = 288230376151711744;
pub const ACCESS_2_VIDEO_ENCODE_READ_BIT_KHR: u64 = 137438953472;
pub const ACCESS_2_VIDEO_ENCODE_WRITE_BIT_KHR: u64 = 274877906944;
pub const ACCESS_2_SHADER_TILE_ATTACHMENT_READ_BIT_QCOM: u64 = 2251799813685248;
pub const ACCESS_2_SHADER_TILE_ATTACHMENT_WRITE_BIT_QCOM: u64 = 4503599627370496;
pub const ACCESS_2_TRANSFORM_FEEDBACK_WRITE_BIT_EXT: u64 = 33554432;
pub const ACCESS_2_TRANSFORM_FEEDBACK_COUNTER_READ_BIT_EXT: u64 = 67108864;
pub const ACCESS_2_TRANSFORM_FEEDBACK_COUNTER_WRITE_BIT_EXT: u64 = 134217728;
pub const ACCESS_2_CONDITIONAL_RENDERING_READ_BIT_EXT: u64 = 1048576;
pub const ACCESS_2_COMMAND_PREPROCESS_READ_BIT_EXT: u64 = 131072;
pub const ACCESS_2_COMMAND_PREPROCESS_WRITE_BIT_EXT: u64 = 262144;
pub const ACCESS_2_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR: u64 = 8388608;
pub const ACCESS_2_ACCELERATION_STRUCTURE_READ_BIT_KHR: u64 = 2097152;
pub const ACCESS_2_ACCELERATION_STRUCTURE_WRITE_BIT_KHR: u64 = 4194304;
pub const ACCESS_2_FRAGMENT_DENSITY_MAP_READ_BIT_EXT: u64 = 16777216;
pub const ACCESS_2_COLOR_ATTACHMENT_READ_NONCOHERENT_BIT_EXT: u64 = 524288;
pub const ACCESS_2_DESCRIPTOR_BUFFER_READ_BIT_EXT: u64 = 2199023255552;
pub const ACCESS_2_INVOCATION_MASK_READ_BIT_HUAWEI: u64 = 549755813888;
pub const ACCESS_2_SHADER_BINDING_TABLE_READ_BIT_KHR: u64 = 1099511627776;
pub const ACCESS_2_MICROMAP_READ_BIT_EXT: u64 = 17592186044416;
pub const ACCESS_2_MICROMAP_WRITE_BIT_EXT: u64 = 35184372088832;
pub const ACCESS_2_OPTICAL_FLOW_READ_BIT_NV: u64 = 4398046511104;
pub const ACCESS_2_OPTICAL_FLOW_WRITE_BIT_NV: u64 = 8796093022208;
pub const ACCESS_2_DATA_GRAPH_READ_BIT_ARM: u64 = 140737488355328;
pub const ACCESS_2_DATA_GRAPH_WRITE_BIT_ARM: u64 = 281474976710656;
pub const ACCESS_2_MEMORY_DECOMPRESSION_READ_BIT_EXT: u64 = 36028797018963968;
pub const ACCESS_2_MEMORY_DECOMPRESSION_WRITE_BIT_EXT: u64 = 72057594037927936;
pub const ATTACHMENT_LOAD_OP_LOAD: u32 = 0;
pub const ATTACHMENT_LOAD_OP_CLEAR: u32 = 1;
pub const ATTACHMENT_LOAD_OP_DONT_CARE: u32 = 2;
pub const ATTACHMENT_LOAD_OP_NONE: u32 = 1000400000;
pub const ATTACHMENT_STORE_OP_STORE: u32 = 0;
pub const ATTACHMENT_STORE_OP_DONT_CARE: u32 = 1;
pub const ATTACHMENT_STORE_OP_NONE: u32 = 1000301000;
pub const BLEND_FACTOR_ZERO: u32 = 0;
pub const BLEND_FACTOR_ONE: u32 = 1;
pub const BLEND_FACTOR_SRC_COLOR: u32 = 2;
pub const BLEND_FACTOR_ONE_MINUS_SRC_COLOR: u32 = 3;
pub const BLEND_FACTOR_DST_COLOR: u32 = 4;
pub const BLEND_FACTOR_ONE_MINUS_DST_COLOR: u32 = 5;
pub const BLEND_FACTOR_SRC_ALPHA: u32 = 6;
pub const BLEND_FACTOR_ONE_MINUS_SRC_ALPHA: u32 = 7;
pub const BLEND_FACTOR_DST_ALPHA: u32 = 8;
pub const BLEND_FACTOR_ONE_MINUS_DST_ALPHA: u32 = 9;
pub const BLEND_FACTOR_CONSTANT_COLOR: u32 = 10;
pub const BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR: u32 = 11;
pub const BLEND_FACTOR_CONSTANT_ALPHA: u32 = 12;
pub const BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA: u32 = 13;
pub const BLEND_FACTOR_SRC_ALPHA_SATURATE: u32 = 14;
pub const BLEND_FACTOR_SRC1_COLOR: u32 = 15;
pub const BLEND_FACTOR_ONE_MINUS_SRC1_COLOR: u32 = 16;
pub const BLEND_FACTOR_SRC1_ALPHA: u32 = 17;
pub const BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA: u32 = 18;
pub const BLEND_OP_ADD: u32 = 0;
pub const BLEND_OP_SUBTRACT: u32 = 1;
pub const BLEND_OP_REVERSE_SUBTRACT: u32 = 2;
pub const BLEND_OP_MIN: u32 = 3;
pub const BLEND_OP_MAX: u32 = 4;
pub const BLEND_OP_ZERO_EXT: u32 = 1000148000;
pub const BLEND_OP_SRC_EXT: u32 = 1000148001;
pub const BLEND_OP_DST_EXT: u32 = 1000148002;
pub const BLEND_OP_SRC_OVER_EXT: u32 = 1000148003;
pub const BLEND_OP_DST_OVER_EXT: u32 = 1000148004;
pub const BLEND_OP_SRC_IN_EXT: u32 = 1000148005;
pub const BLEND_OP_DST_IN_EXT: u32 = 1000148006;
pub const BLEND_OP_SRC_OUT_EXT: u32 = 1000148007;
pub const BLEND_OP_DST_OUT_EXT: u32 = 1000148008;
pub const BLEND_OP_SRC_ATOP_EXT: u32 = 1000148009;
pub const BLEND_OP_DST_ATOP_EXT: u32 = 1000148010;
pub const BLEND_OP_XOR_EXT: u32 = 1000148011;
pub const BLEND_OP_MULTIPLY_EXT: u32 = 1000148012;
pub const BLEND_OP_SCREEN_EXT: u32 = 1000148013;
pub const BLEND_OP_OVERLAY_EXT: u32 = 1000148014;
pub const BLEND_OP_DARKEN_EXT: u32 = 1000148015;
pub const BLEND_OP_LIGHTEN_EXT: u32 = 1000148016;
pub const BLEND_OP_COLORDODGE_EXT: u32 = 1000148017;
pub const BLEND_OP_COLORBURN_EXT: u32 = 1000148018;
pub const BLEND_OP_HARDLIGHT_EXT: u32 = 1000148019;
pub const BLEND_OP_SOFTLIGHT_EXT: u32 = 1000148020;
pub const BLEND_OP_DIFFERENCE_EXT: u32 = 1000148021;
pub const BLEND_OP_EXCLUSION_EXT: u32 = 1000148022;
pub const BLEND_OP_INVERT_EXT: u32 = 1000148023;
pub const BLEND_OP_INVERT_RGB_EXT: u32 = 1000148024;
pub const BLEND_OP_LINEARDODGE_EXT: u32 = 1000148025;
pub const BLEND_OP_LINEARBURN_EXT: u32 = 1000148026;
pub const BLEND_OP_VIVIDLIGHT_EXT: u32 = 1000148027;
pub const BLEND_OP_LINEARLIGHT_EXT: u32 = 1000148028;
pub const BLEND_OP_PINLIGHT_EXT: u32 = 1000148029;
pub const BLEND_OP_HARDMIX_EXT: u32 = 1000148030;
pub const BLEND_OP_HSL_HUE_EXT: u32 = 1000148031;
pub const BLEND_OP_HSL_SATURATION_EXT: u32 = 1000148032;
pub const BLEND_OP_HSL_COLOR_EXT: u32 = 1000148033;
pub const BLEND_OP_HSL_LUMINOSITY_EXT: u32 = 1000148034;
pub const BLEND_OP_PLUS_EXT: u32 = 1000148035;
pub const BLEND_OP_PLUS_CLAMPED_EXT: u32 = 1000148036;
pub const BLEND_OP_PLUS_CLAMPED_ALPHA_EXT: u32 = 1000148037;
pub const BLEND_OP_PLUS_DARKER_EXT: u32 = 1000148038;
pub const BLEND_OP_MINUS_EXT: u32 = 1000148039;
pub const BLEND_OP_MINUS_CLAMPED_EXT: u32 = 1000148040;
pub const BLEND_OP_CONTRAST_EXT: u32 = 1000148041;
pub const BLEND_OP_INVERT_OVG_EXT: u32 = 1000148042;
pub const BLEND_OP_RED_EXT: u32 = 1000148043;
pub const BLEND_OP_GREEN_EXT: u32 = 1000148044;
pub const BLEND_OP_BLUE_EXT: u32 = 1000148045;
pub const BORDER_COLOR_FLOAT_TRANSPARENT_BLACK: u32 = 0;
pub const BORDER_COLOR_INT_TRANSPARENT_BLACK: u32 = 1;
pub const BORDER_COLOR_FLOAT_OPAQUE_BLACK: u32 = 2;
pub const BORDER_COLOR_INT_OPAQUE_BLACK: u32 = 3;
pub const BORDER_COLOR_FLOAT_OPAQUE_WHITE: u32 = 4;
pub const BORDER_COLOR_INT_OPAQUE_WHITE: u32 = 5;
pub const BORDER_COLOR_FLOAT_CUSTOM_EXT: u32 = 1000287003;
pub const BORDER_COLOR_INT_CUSTOM_EXT: u32 = 1000287004;
pub const BUFFER_CREATE_SPARSE_BINDING_BIT: u32 = 1;
pub const BUFFER_CREATE_SPARSE_RESIDENCY_BIT: u32 = 2;
pub const BUFFER_CREATE_SPARSE_ALIASED_BIT: u32 = 4;
pub const BUFFER_CREATE_PROTECTED_BIT: u32 = 8;
pub const BUFFER_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT: u32 = 16;
pub const BUFFER_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT: u32 = 32;
pub const BUFFER_CREATE_VIDEO_PROFILE_INDEPENDENT_BIT_KHR: u32 = 64;
pub const BUFFER_USAGE_TRANSFER_SRC_BIT: u32 = 1;
pub const BUFFER_USAGE_TRANSFER_DST_BIT: u32 = 2;
pub const BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT: u32 = 4;
pub const BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT: u32 = 8;
pub const BUFFER_USAGE_UNIFORM_BUFFER_BIT: u32 = 16;
pub const BUFFER_USAGE_STORAGE_BUFFER_BIT: u32 = 32;
pub const BUFFER_USAGE_INDEX_BUFFER_BIT: u32 = 64;
pub const BUFFER_USAGE_VERTEX_BUFFER_BIT: u32 = 128;
pub const BUFFER_USAGE_INDIRECT_BUFFER_BIT: u32 = 256;
pub const BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT: u32 = 131072;
pub const BUFFER_USAGE_VIDEO_DECODE_SRC_BIT_KHR: u32 = 8192;
pub const BUFFER_USAGE_VIDEO_DECODE_DST_BIT_KHR: u32 = 16384;
pub const BUFFER_USAGE_TRANSFORM_FEEDBACK_BUFFER_BIT_EXT: u32 = 2048;
pub const BUFFER_USAGE_TRANSFORM_FEEDBACK_COUNTER_BUFFER_BIT_EXT: u32 = 4096;
pub const BUFFER_USAGE_CONDITIONAL_RENDERING_BIT_EXT: u32 = 512;
pub const BUFFER_USAGE_EXECUTION_GRAPH_SCRATCH_BIT_AMDX: u32 = 33554432;
pub const BUFFER_USAGE_DESCRIPTOR_HEAP_BIT_EXT: u32 = 268435456;
pub const BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR: u32 = 524288;
pub const BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR: u32 = 1048576;
pub const BUFFER_USAGE_SHADER_BINDING_TABLE_BIT_KHR: u32 = 1024;
pub const BUFFER_USAGE_VIDEO_ENCODE_DST_BIT_KHR: u32 = 32768;
pub const BUFFER_USAGE_VIDEO_ENCODE_SRC_BIT_KHR: u32 = 65536;
pub const BUFFER_USAGE_SAMPLER_DESCRIPTOR_BUFFER_BIT_EXT: u32 = 2097152;
pub const BUFFER_USAGE_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT: u32 = 4194304;
pub const BUFFER_USAGE_PUSH_DESCRIPTORS_DESCRIPTOR_BUFFER_BIT_EXT: u32 = 67108864;
pub const BUFFER_USAGE_MICROMAP_BUILD_INPUT_READ_ONLY_BIT_EXT: u32 = 8388608;
pub const BUFFER_USAGE_MICROMAP_STORAGE_BIT_EXT: u32 = 16777216;
pub const BUFFER_USAGE_TILE_MEMORY_BIT_QCOM: u32 = 134217728;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_UPDATE_BIT_KHR: u32 = 1;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR: u32 = 2;
pub const BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR: u32 = 4;
pub const BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR: u32 = 8;
pub const BUILD_ACCELERATION_STRUCTURE_LOW_MEMORY_BIT_KHR: u32 = 16;
pub const BUILD_ACCELERATION_STRUCTURE_MOTION_BIT_NV: u32 = 32;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_OPACITY_MICROMAP_DATA_UPDATE_BIT_EXT: u32 = 256;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_DISPLACEMENT_MICROMAP_UPDATE_BIT_NV: u32 = 512;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_DATA_ACCESS_BIT_KHR: u32 = 2048;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_CLUSTER_OPACITY_MICROMAPS_BIT_NV: u32 = 4096;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_OPACITY_MICROMAP_UPDATE_BIT_KHR: u32 = 64;
pub const BUILD_ACCELERATION_STRUCTURE_ALLOW_DISABLE_OPACITY_MICROMAPS_BIT_KHR: u32 = 128;
pub const BUILD_ACCELERATION_STRUCTURE_MICROMAP_LOSSY_BIT_KHR: u32 = 1024;
pub const BUILD_ACCELERATION_STRUCTURE_MODE_BUILD_KHR: u32 = 0;
pub const BUILD_ACCELERATION_STRUCTURE_MODE_UPDATE_KHR: u32 = 1;
pub const COLOR_COMPONENT_R_BIT: u32 = 1;
pub const COLOR_COMPONENT_G_BIT: u32 = 2;
pub const COLOR_COMPONENT_B_BIT: u32 = 4;
pub const COLOR_COMPONENT_A_BIT: u32 = 8;
pub const COLOR_SPACE_SRGB_NONLINEAR_KHR: u32 = 0;
pub const COLOR_SPACE_DISPLAY_P3_NONLINEAR_EXT: u32 = 1000104001;
pub const COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT: u32 = 1000104002;
pub const COLOR_SPACE_DISPLAY_P3_LINEAR_EXT: u32 = 1000104003;
pub const COLOR_SPACE_DCI_P3_NONLINEAR_EXT: u32 = 1000104004;
pub const COLOR_SPACE_BT709_LINEAR_EXT: u32 = 1000104005;
pub const COLOR_SPACE_BT709_NONLINEAR_EXT: u32 = 1000104006;
pub const COLOR_SPACE_BT2020_LINEAR_EXT: u32 = 1000104007;
pub const COLOR_SPACE_HDR10_ST2084_EXT: u32 = 1000104008;
pub const COLOR_SPACE_DOLBYVISION_EXT: u32 = 1000104009;
pub const COLOR_SPACE_HDR10_HLG_EXT: u32 = 1000104010;
pub const COLOR_SPACE_ADOBERGB_LINEAR_EXT: u32 = 1000104011;
pub const COLOR_SPACE_ADOBERGB_NONLINEAR_EXT: u32 = 1000104012;
pub const COLOR_SPACE_PASS_THROUGH_EXT: u32 = 1000104013;
pub const COLOR_SPACE_EXTENDED_SRGB_NONLINEAR_EXT: u32 = 1000104014;
pub const COLOR_SPACE_DISPLAY_NATIVE_AMD: u32 = 1000213000;
pub const COMMAND_BUFFER_LEVEL_PRIMARY: u32 = 0;
pub const COMMAND_BUFFER_LEVEL_SECONDARY: u32 = 1;
pub const COMMAND_BUFFER_RESET_RELEASE_RESOURCES_BIT: u32 = 1;
pub const COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT: u32 = 1;
pub const COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT: u32 = 2;
pub const COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT: u32 = 4;
pub const COMMAND_POOL_CREATE_TRANSIENT_BIT: u32 = 1;
pub const COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT: u32 = 2;
pub const COMMAND_POOL_CREATE_PROTECTED_BIT: u32 = 4;
pub const COMPARE_OP_NEVER: u32 = 0;
pub const COMPARE_OP_LESS: u32 = 1;
pub const COMPARE_OP_EQUAL: u32 = 2;
pub const COMPARE_OP_LESS_OR_EQUAL: u32 = 3;
pub const COMPARE_OP_GREATER: u32 = 4;
pub const COMPARE_OP_NOT_EQUAL: u32 = 5;
pub const COMPARE_OP_GREATER_OR_EQUAL: u32 = 6;
pub const COMPARE_OP_ALWAYS: u32 = 7;
pub const COMPONENT_SWIZZLE_IDENTITY: u32 = 0;
pub const COMPONENT_SWIZZLE_ZERO: u32 = 1;
pub const COMPONENT_SWIZZLE_ONE: u32 = 2;
pub const COMPONENT_SWIZZLE_R: u32 = 3;
pub const COMPONENT_SWIZZLE_G: u32 = 4;
pub const COMPONENT_SWIZZLE_B: u32 = 5;
pub const COMPONENT_SWIZZLE_A: u32 = 6;
pub const COMPOSITE_ALPHA_OPAQUE_BIT_KHR: u32 = 1;
pub const COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR: u32 = 2;
pub const COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR: u32 = 4;
pub const COMPOSITE_ALPHA_INHERIT_BIT_KHR: u32 = 8;
pub const CULL_MODE_NONE: u32 = 0;
pub const CULL_MODE_FRONT_BIT: u32 = 1;
pub const CULL_MODE_BACK_BIT: u32 = 2;
pub const CULL_MODE_FRONT_AND_BACK: u32 = 3;
pub const DEPENDENCY_BY_REGION_BIT: u32 = 1;
pub const DEPENDENCY_DEVICE_GROUP_BIT: u32 = 4;
pub const DEPENDENCY_VIEW_LOCAL_BIT: u32 = 2;
pub const DEPENDENCY_FEEDBACK_LOOP_BIT_EXT: u32 = 8;
pub const DEPENDENCY_QUEUE_FAMILY_OWNERSHIP_TRANSFER_USE_ALL_STAGES_BIT_KHR: u32 = 32;
pub const DEPENDENCY_ASYMMETRIC_EVENT_BIT_KHR: u32 = 64;
pub const DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT: u32 = 1;
pub const DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT: u32 = 2;
pub const DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT: u32 = 4;
pub const DESCRIPTOR_BINDING_VARIABLE_DESCRIPTOR_COUNT_BIT: u32 = 8;
pub const DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT: u32 = 1;
pub const DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT: u32 = 2;
pub const DESCRIPTOR_POOL_CREATE_HOST_ONLY_BIT_EXT: u32 = 4;
pub const DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_SETS_BIT_NV: u32 = 8;
pub const DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_POOLS_BIT_NV: u32 = 16;
pub const DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT: u32 = 2;
pub const DESCRIPTOR_SET_LAYOUT_CREATE_PUSH_DESCRIPTOR_BIT: u32 = 1;
pub const DESCRIPTOR_SET_LAYOUT_CREATE_DESCRIPTOR_BUFFER_BIT_EXT: u32 = 16;
pub const DESCRIPTOR_SET_LAYOUT_CREATE_EMBEDDED_IMMUTABLE_SAMPLERS_BIT_EXT: u32 = 32;
pub const DESCRIPTOR_SET_LAYOUT_CREATE_INDIRECT_BINDABLE_BIT_NV: u32 = 128;
pub const DESCRIPTOR_SET_LAYOUT_CREATE_HOST_ONLY_POOL_BIT_EXT: u32 = 4;
pub const DESCRIPTOR_SET_LAYOUT_CREATE_PER_STAGE_BIT_NV: u32 = 64;
pub const DESCRIPTOR_TYPE_SAMPLER: u32 = 0;
pub const DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER: u32 = 1;
pub const DESCRIPTOR_TYPE_SAMPLED_IMAGE: u32 = 2;
pub const DESCRIPTOR_TYPE_STORAGE_IMAGE: u32 = 3;
pub const DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER: u32 = 4;
pub const DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER: u32 = 5;
pub const DESCRIPTOR_TYPE_UNIFORM_BUFFER: u32 = 6;
pub const DESCRIPTOR_TYPE_STORAGE_BUFFER: u32 = 7;
pub const DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC: u32 = 8;
pub const DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC: u32 = 9;
pub const DESCRIPTOR_TYPE_INPUT_ATTACHMENT: u32 = 10;
pub const DESCRIPTOR_TYPE_INLINE_UNIFORM_BLOCK: u32 = 1000138000;
pub const DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR: u32 = 1000150000;
pub const DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_NV: u32 = 1000165000;
pub const DESCRIPTOR_TYPE_SAMPLE_WEIGHT_IMAGE_QCOM: u32 = 1000440000;
pub const DESCRIPTOR_TYPE_BLOCK_MATCH_IMAGE_QCOM: u32 = 1000440001;
pub const DESCRIPTOR_TYPE_TENSOR_ARM: u32 = 1000460000;
pub const DESCRIPTOR_TYPE_MUTABLE_EXT: u32 = 1000351000;
pub const DESCRIPTOR_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_NV: u32 = 1000570000;
pub const DEVICE_QUEUE_CREATE_PROTECTED_BIT: u32 = 1;
pub const DEVICE_QUEUE_CREATE_INTERNALLY_SYNCHRONIZED_BIT_KHR: u32 = 4;
pub const DYNAMIC_STATE_VIEWPORT: u32 = 0;
pub const DYNAMIC_STATE_SCISSOR: u32 = 1;
pub const DYNAMIC_STATE_LINE_WIDTH: u32 = 2;
pub const DYNAMIC_STATE_DEPTH_BIAS: u32 = 3;
pub const DYNAMIC_STATE_BLEND_CONSTANTS: u32 = 4;
pub const DYNAMIC_STATE_DEPTH_BOUNDS: u32 = 5;
pub const DYNAMIC_STATE_STENCIL_COMPARE_MASK: u32 = 6;
pub const DYNAMIC_STATE_STENCIL_WRITE_MASK: u32 = 7;
pub const DYNAMIC_STATE_STENCIL_REFERENCE: u32 = 8;
pub const DYNAMIC_STATE_CULL_MODE: u32 = 1000267000;
pub const DYNAMIC_STATE_FRONT_FACE: u32 = 1000267001;
pub const DYNAMIC_STATE_PRIMITIVE_TOPOLOGY: u32 = 1000267002;
pub const DYNAMIC_STATE_VIEWPORT_WITH_COUNT: u32 = 1000267003;
pub const DYNAMIC_STATE_SCISSOR_WITH_COUNT: u32 = 1000267004;
pub const DYNAMIC_STATE_VERTEX_INPUT_BINDING_STRIDE: u32 = 1000267005;
pub const DYNAMIC_STATE_DEPTH_TEST_ENABLE: u32 = 1000267006;
pub const DYNAMIC_STATE_DEPTH_WRITE_ENABLE: u32 = 1000267007;
pub const DYNAMIC_STATE_DEPTH_COMPARE_OP: u32 = 1000267008;
pub const DYNAMIC_STATE_DEPTH_BOUNDS_TEST_ENABLE: u32 = 1000267009;
pub const DYNAMIC_STATE_STENCIL_TEST_ENABLE: u32 = 1000267010;
pub const DYNAMIC_STATE_STENCIL_OP: u32 = 1000267011;
pub const DYNAMIC_STATE_RASTERIZER_DISCARD_ENABLE: u32 = 1000377001;
pub const DYNAMIC_STATE_DEPTH_BIAS_ENABLE: u32 = 1000377002;
pub const DYNAMIC_STATE_PRIMITIVE_RESTART_ENABLE: u32 = 1000377004;
pub const DYNAMIC_STATE_LINE_STIPPLE: u32 = 1000259000;
pub const DYNAMIC_STATE_VIEWPORT_W_SCALING_NV: u32 = 1000087000;
pub const DYNAMIC_STATE_DISCARD_RECTANGLE_EXT: u32 = 1000099000;
pub const DYNAMIC_STATE_DISCARD_RECTANGLE_ENABLE_EXT: u32 = 1000099001;
pub const DYNAMIC_STATE_DISCARD_RECTANGLE_MODE_EXT: u32 = 1000099002;
pub const DYNAMIC_STATE_SAMPLE_LOCATIONS_EXT: u32 = 1000143000;
pub const DYNAMIC_STATE_RAY_TRACING_PIPELINE_STACK_SIZE_KHR: u32 = 1000347000;
pub const DYNAMIC_STATE_VIEWPORT_SHADING_RATE_PALETTE_NV: u32 = 1000164004;
pub const DYNAMIC_STATE_VIEWPORT_COARSE_SAMPLE_ORDER_NV: u32 = 1000164006;
pub const DYNAMIC_STATE_EXCLUSIVE_SCISSOR_ENABLE_NV: u32 = 1000205000;
pub const DYNAMIC_STATE_EXCLUSIVE_SCISSOR_NV: u32 = 1000205001;
pub const DYNAMIC_STATE_FRAGMENT_SHADING_RATE_KHR: u32 = 1000226000;
pub const DYNAMIC_STATE_VERTEX_INPUT_EXT: u32 = 1000352000;
pub const DYNAMIC_STATE_PATCH_CONTROL_POINTS_EXT: u32 = 1000377000;
pub const DYNAMIC_STATE_LOGIC_OP_EXT: u32 = 1000377003;
pub const DYNAMIC_STATE_COLOR_WRITE_ENABLE_EXT: u32 = 1000381000;
pub const DYNAMIC_STATE_DEPTH_CLAMP_ENABLE_EXT: u32 = 1000455003;
pub const DYNAMIC_STATE_POLYGON_MODE_EXT: u32 = 1000455004;
pub const DYNAMIC_STATE_RASTERIZATION_SAMPLES_EXT: u32 = 1000455005;
pub const DYNAMIC_STATE_SAMPLE_MASK_EXT: u32 = 1000455006;
pub const DYNAMIC_STATE_ALPHA_TO_COVERAGE_ENABLE_EXT: u32 = 1000455007;
pub const DYNAMIC_STATE_ALPHA_TO_ONE_ENABLE_EXT: u32 = 1000455008;
pub const DYNAMIC_STATE_LOGIC_OP_ENABLE_EXT: u32 = 1000455009;
pub const DYNAMIC_STATE_COLOR_BLEND_ENABLE_EXT: u32 = 1000455010;
pub const DYNAMIC_STATE_COLOR_BLEND_EQUATION_EXT: u32 = 1000455011;
pub const DYNAMIC_STATE_COLOR_WRITE_MASK_EXT: u32 = 1000455012;
pub const DYNAMIC_STATE_TESSELLATION_DOMAIN_ORIGIN_EXT: u32 = 1000455002;
pub const DYNAMIC_STATE_RASTERIZATION_STREAM_EXT: u32 = 1000455013;
pub const DYNAMIC_STATE_CONSERVATIVE_RASTERIZATION_MODE_EXT: u32 = 1000455014;
pub const DYNAMIC_STATE_EXTRA_PRIMITIVE_OVERESTIMATION_SIZE_EXT: u32 = 1000455015;
pub const DYNAMIC_STATE_DEPTH_CLIP_ENABLE_EXT: u32 = 1000455016;
pub const DYNAMIC_STATE_SAMPLE_LOCATIONS_ENABLE_EXT: u32 = 1000455017;
pub const DYNAMIC_STATE_COLOR_BLEND_ADVANCED_EXT: u32 = 1000455018;
pub const DYNAMIC_STATE_PROVOKING_VERTEX_MODE_EXT: u32 = 1000455019;
pub const DYNAMIC_STATE_LINE_RASTERIZATION_MODE_EXT: u32 = 1000455020;
pub const DYNAMIC_STATE_LINE_STIPPLE_ENABLE_EXT: u32 = 1000455021;
pub const DYNAMIC_STATE_DEPTH_CLIP_NEGATIVE_ONE_TO_ONE_EXT: u32 = 1000455022;
pub const DYNAMIC_STATE_VIEWPORT_W_SCALING_ENABLE_NV: u32 = 1000455023;
pub const DYNAMIC_STATE_VIEWPORT_SWIZZLE_NV: u32 = 1000455024;
pub const DYNAMIC_STATE_COVERAGE_TO_COLOR_ENABLE_NV: u32 = 1000455025;
pub const DYNAMIC_STATE_COVERAGE_TO_COLOR_LOCATION_NV: u32 = 1000455026;
pub const DYNAMIC_STATE_COVERAGE_MODULATION_MODE_NV: u32 = 1000455027;
pub const DYNAMIC_STATE_COVERAGE_MODULATION_TABLE_ENABLE_NV: u32 = 1000455028;
pub const DYNAMIC_STATE_COVERAGE_MODULATION_TABLE_NV: u32 = 1000455029;
pub const DYNAMIC_STATE_SHADING_RATE_IMAGE_ENABLE_NV: u32 = 1000455030;
pub const DYNAMIC_STATE_REPRESENTATIVE_FRAGMENT_TEST_ENABLE_NV: u32 = 1000455031;
pub const DYNAMIC_STATE_COVERAGE_REDUCTION_MODE_NV: u32 = 1000455032;
pub const DYNAMIC_STATE_ATTACHMENT_FEEDBACK_LOOP_ENABLE_EXT: u32 = 1000524000;
pub const DYNAMIC_STATE_DEPTH_CLAMP_RANGE_EXT: u32 = 1000582000;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT: u32 = 1;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT: u32 = 2;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT: u32 = 4;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_BIT: u32 = 8;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_KMT_BIT: u32 = 16;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_HEAP_BIT: u32 = 32;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT: u32 = 64;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_DMA_BUF_BIT_EXT: u32 = 512;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_ANDROID_HARDWARE_BUFFER_BIT_ANDROID: u32 = 1024;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_HOST_ALLOCATION_BIT_EXT: u32 = 128;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_HOST_MAPPED_FOREIGN_MEMORY_BIT_EXT: u32 = 256;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_ZIRCON_VMO_BIT_FUCHSIA: u32 = 2048;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_RDMA_ADDRESS_BIT_NV: u32 = 4096;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_OH_NATIVE_BUFFER_BIT_OHOS: u32 = 32768;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_SCREEN_BUFFER_BIT_QNX: u32 = 16384;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_MTLBUFFER_BIT_EXT: u32 = 65536;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_MTLTEXTURE_BIT_EXT: u32 = 131072;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_MTLHEAP_BIT_EXT: u32 = 262144;
pub const FENCE_CREATE_SIGNALED_BIT: u32 = 1;
pub const FILTER_NEAREST: u32 = 0;
pub const FILTER_LINEAR: u32 = 1;
pub const FILTER_CUBIC_EXT: u32 = 1000015000;
pub const FORMAT_UNDEFINED: u32 = 0;
pub const FORMAT_R4G4_UNORM_PACK8: u32 = 1;
pub const FORMAT_R4G4B4A4_UNORM_PACK16: u32 = 2;
pub const FORMAT_B4G4R4A4_UNORM_PACK16: u32 = 3;
pub const FORMAT_R5G6B5_UNORM_PACK16: u32 = 4;
pub const FORMAT_B5G6R5_UNORM_PACK16: u32 = 5;
pub const FORMAT_R5G5B5A1_UNORM_PACK16: u32 = 6;
pub const FORMAT_B5G5R5A1_UNORM_PACK16: u32 = 7;
pub const FORMAT_A1R5G5B5_UNORM_PACK16: u32 = 8;
pub const FORMAT_R8_UNORM: u32 = 9;
pub const FORMAT_R8_SNORM: u32 = 10;
pub const FORMAT_R8_USCALED: u32 = 11;
pub const FORMAT_R8_SSCALED: u32 = 12;
pub const FORMAT_R8_UINT: u32 = 13;
pub const FORMAT_R8_SINT: u32 = 14;
pub const FORMAT_R8_SRGB: u32 = 15;
pub const FORMAT_R8G8_UNORM: u32 = 16;
pub const FORMAT_R8G8_SNORM: u32 = 17;
pub const FORMAT_R8G8_USCALED: u32 = 18;
pub const FORMAT_R8G8_SSCALED: u32 = 19;
pub const FORMAT_R8G8_UINT: u32 = 20;
pub const FORMAT_R8G8_SINT: u32 = 21;
pub const FORMAT_R8G8_SRGB: u32 = 22;
pub const FORMAT_R8G8B8_UNORM: u32 = 23;
pub const FORMAT_R8G8B8_SNORM: u32 = 24;
pub const FORMAT_R8G8B8_USCALED: u32 = 25;
pub const FORMAT_R8G8B8_SSCALED: u32 = 26;
pub const FORMAT_R8G8B8_UINT: u32 = 27;
pub const FORMAT_R8G8B8_SINT: u32 = 28;
pub const FORMAT_R8G8B8_SRGB: u32 = 29;
pub const FORMAT_B8G8R8_UNORM: u32 = 30;
pub const FORMAT_B8G8R8_SNORM: u32 = 31;
pub const FORMAT_B8G8R8_USCALED: u32 = 32;
pub const FORMAT_B8G8R8_SSCALED: u32 = 33;
pub const FORMAT_B8G8R8_UINT: u32 = 34;
pub const FORMAT_B8G8R8_SINT: u32 = 35;
pub const FORMAT_B8G8R8_SRGB: u32 = 36;
pub const FORMAT_R8G8B8A8_UNORM: u32 = 37;
pub const FORMAT_R8G8B8A8_SNORM: u32 = 38;
pub const FORMAT_R8G8B8A8_USCALED: u32 = 39;
pub const FORMAT_R8G8B8A8_SSCALED: u32 = 40;
pub const FORMAT_R8G8B8A8_UINT: u32 = 41;
pub const FORMAT_R8G8B8A8_SINT: u32 = 42;
pub const FORMAT_R8G8B8A8_SRGB: u32 = 43;
pub const FORMAT_B8G8R8A8_UNORM: u32 = 44;
pub const FORMAT_B8G8R8A8_SNORM: u32 = 45;
pub const FORMAT_B8G8R8A8_USCALED: u32 = 46;
pub const FORMAT_B8G8R8A8_SSCALED: u32 = 47;
pub const FORMAT_B8G8R8A8_UINT: u32 = 48;
pub const FORMAT_B8G8R8A8_SINT: u32 = 49;
pub const FORMAT_B8G8R8A8_SRGB: u32 = 50;
pub const FORMAT_A8B8G8R8_UNORM_PACK32: u32 = 51;
pub const FORMAT_A8B8G8R8_SNORM_PACK32: u32 = 52;
pub const FORMAT_A8B8G8R8_USCALED_PACK32: u32 = 53;
pub const FORMAT_A8B8G8R8_SSCALED_PACK32: u32 = 54;
pub const FORMAT_A8B8G8R8_UINT_PACK32: u32 = 55;
pub const FORMAT_A8B8G8R8_SINT_PACK32: u32 = 56;
pub const FORMAT_A8B8G8R8_SRGB_PACK32: u32 = 57;
pub const FORMAT_A2R10G10B10_UNORM_PACK32: u32 = 58;
pub const FORMAT_A2R10G10B10_SNORM_PACK32: u32 = 59;
pub const FORMAT_A2R10G10B10_USCALED_PACK32: u32 = 60;
pub const FORMAT_A2R10G10B10_SSCALED_PACK32: u32 = 61;
pub const FORMAT_A2R10G10B10_UINT_PACK32: u32 = 62;
pub const FORMAT_A2R10G10B10_SINT_PACK32: u32 = 63;
pub const FORMAT_A2B10G10R10_UNORM_PACK32: u32 = 64;
pub const FORMAT_A2B10G10R10_SNORM_PACK32: u32 = 65;
pub const FORMAT_A2B10G10R10_USCALED_PACK32: u32 = 66;
pub const FORMAT_A2B10G10R10_SSCALED_PACK32: u32 = 67;
pub const FORMAT_A2B10G10R10_UINT_PACK32: u32 = 68;
pub const FORMAT_A2B10G10R10_SINT_PACK32: u32 = 69;
pub const FORMAT_R16_UNORM: u32 = 70;
pub const FORMAT_R16_SNORM: u32 = 71;
pub const FORMAT_R16_USCALED: u32 = 72;
pub const FORMAT_R16_SSCALED: u32 = 73;
pub const FORMAT_R16_UINT: u32 = 74;
pub const FORMAT_R16_SINT: u32 = 75;
pub const FORMAT_R16_SFLOAT: u32 = 76;
pub const FORMAT_R16G16_UNORM: u32 = 77;
pub const FORMAT_R16G16_SNORM: u32 = 78;
pub const FORMAT_R16G16_USCALED: u32 = 79;
pub const FORMAT_R16G16_SSCALED: u32 = 80;
pub const FORMAT_R16G16_UINT: u32 = 81;
pub const FORMAT_R16G16_SINT: u32 = 82;
pub const FORMAT_R16G16_SFLOAT: u32 = 83;
pub const FORMAT_R16G16B16_UNORM: u32 = 84;
pub const FORMAT_R16G16B16_SNORM: u32 = 85;
pub const FORMAT_R16G16B16_USCALED: u32 = 86;
pub const FORMAT_R16G16B16_SSCALED: u32 = 87;
pub const FORMAT_R16G16B16_UINT: u32 = 88;
pub const FORMAT_R16G16B16_SINT: u32 = 89;
pub const FORMAT_R16G16B16_SFLOAT: u32 = 90;
pub const FORMAT_R16G16B16A16_UNORM: u32 = 91;
pub const FORMAT_R16G16B16A16_SNORM: u32 = 92;
pub const FORMAT_R16G16B16A16_USCALED: u32 = 93;
pub const FORMAT_R16G16B16A16_SSCALED: u32 = 94;
pub const FORMAT_R16G16B16A16_UINT: u32 = 95;
pub const FORMAT_R16G16B16A16_SINT: u32 = 96;
pub const FORMAT_R16G16B16A16_SFLOAT: u32 = 97;
pub const FORMAT_R32_UINT: u32 = 98;
pub const FORMAT_R32_SINT: u32 = 99;
pub const FORMAT_R32_SFLOAT: u32 = 100;
pub const FORMAT_R32G32_UINT: u32 = 101;
pub const FORMAT_R32G32_SINT: u32 = 102;
pub const FORMAT_R32G32_SFLOAT: u32 = 103;
pub const FORMAT_R32G32B32_UINT: u32 = 104;
pub const FORMAT_R32G32B32_SINT: u32 = 105;
pub const FORMAT_R32G32B32_SFLOAT: u32 = 106;
pub const FORMAT_R32G32B32A32_UINT: u32 = 107;
pub const FORMAT_R32G32B32A32_SINT: u32 = 108;
pub const FORMAT_R32G32B32A32_SFLOAT: u32 = 109;
pub const FORMAT_R64_UINT: u32 = 110;
pub const FORMAT_R64_SINT: u32 = 111;
pub const FORMAT_R64_SFLOAT: u32 = 112;
pub const FORMAT_R64G64_UINT: u32 = 113;
pub const FORMAT_R64G64_SINT: u32 = 114;
pub const FORMAT_R64G64_SFLOAT: u32 = 115;
pub const FORMAT_R64G64B64_UINT: u32 = 116;
pub const FORMAT_R64G64B64_SINT: u32 = 117;
pub const FORMAT_R64G64B64_SFLOAT: u32 = 118;
pub const FORMAT_R64G64B64A64_UINT: u32 = 119;
pub const FORMAT_R64G64B64A64_SINT: u32 = 120;
pub const FORMAT_R64G64B64A64_SFLOAT: u32 = 121;
pub const FORMAT_B10G11R11_UFLOAT_PACK32: u32 = 122;
pub const FORMAT_E5B9G9R9_UFLOAT_PACK32: u32 = 123;
pub const FORMAT_D16_UNORM: u32 = 124;
pub const FORMAT_X8_D24_UNORM_PACK32: u32 = 125;
pub const FORMAT_D32_SFLOAT: u32 = 126;
pub const FORMAT_S8_UINT: u32 = 127;
pub const FORMAT_D16_UNORM_S8_UINT: u32 = 128;
pub const FORMAT_D24_UNORM_S8_UINT: u32 = 129;
pub const FORMAT_D32_SFLOAT_S8_UINT: u32 = 130;
pub const FORMAT_BC1_RGB_UNORM_BLOCK: u32 = 131;
pub const FORMAT_BC1_RGB_SRGB_BLOCK: u32 = 132;
pub const FORMAT_BC1_RGBA_UNORM_BLOCK: u32 = 133;
pub const FORMAT_BC1_RGBA_SRGB_BLOCK: u32 = 134;
pub const FORMAT_BC2_UNORM_BLOCK: u32 = 135;
pub const FORMAT_BC2_SRGB_BLOCK: u32 = 136;
pub const FORMAT_BC3_UNORM_BLOCK: u32 = 137;
pub const FORMAT_BC3_SRGB_BLOCK: u32 = 138;
pub const FORMAT_BC4_UNORM_BLOCK: u32 = 139;
pub const FORMAT_BC4_SNORM_BLOCK: u32 = 140;
pub const FORMAT_BC5_UNORM_BLOCK: u32 = 141;
pub const FORMAT_BC5_SNORM_BLOCK: u32 = 142;
pub const FORMAT_BC6H_UFLOAT_BLOCK: u32 = 143;
pub const FORMAT_BC6H_SFLOAT_BLOCK: u32 = 144;
pub const FORMAT_BC7_UNORM_BLOCK: u32 = 145;
pub const FORMAT_BC7_SRGB_BLOCK: u32 = 146;
pub const FORMAT_ETC2_R8G8B8_UNORM_BLOCK: u32 = 147;
pub const FORMAT_ETC2_R8G8B8_SRGB_BLOCK: u32 = 148;
pub const FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK: u32 = 149;
pub const FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK: u32 = 150;
pub const FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK: u32 = 151;
pub const FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK: u32 = 152;
pub const FORMAT_EAC_R11_UNORM_BLOCK: u32 = 153;
pub const FORMAT_EAC_R11_SNORM_BLOCK: u32 = 154;
pub const FORMAT_EAC_R11G11_UNORM_BLOCK: u32 = 155;
pub const FORMAT_EAC_R11G11_SNORM_BLOCK: u32 = 156;
pub const FORMAT_ASTC_4x4_UNORM_BLOCK: u32 = 157;
pub const FORMAT_ASTC_4x4_SRGB_BLOCK: u32 = 158;
pub const FORMAT_ASTC_5x4_UNORM_BLOCK: u32 = 159;
pub const FORMAT_ASTC_5x4_SRGB_BLOCK: u32 = 160;
pub const FORMAT_ASTC_5x5_UNORM_BLOCK: u32 = 161;
pub const FORMAT_ASTC_5x5_SRGB_BLOCK: u32 = 162;
pub const FORMAT_ASTC_6x5_UNORM_BLOCK: u32 = 163;
pub const FORMAT_ASTC_6x5_SRGB_BLOCK: u32 = 164;
pub const FORMAT_ASTC_6x6_UNORM_BLOCK: u32 = 165;
pub const FORMAT_ASTC_6x6_SRGB_BLOCK: u32 = 166;
pub const FORMAT_ASTC_8x5_UNORM_BLOCK: u32 = 167;
pub const FORMAT_ASTC_8x5_SRGB_BLOCK: u32 = 168;
pub const FORMAT_ASTC_8x6_UNORM_BLOCK: u32 = 169;
pub const FORMAT_ASTC_8x6_SRGB_BLOCK: u32 = 170;
pub const FORMAT_ASTC_8x8_UNORM_BLOCK: u32 = 171;
pub const FORMAT_ASTC_8x8_SRGB_BLOCK: u32 = 172;
pub const FORMAT_ASTC_10x5_UNORM_BLOCK: u32 = 173;
pub const FORMAT_ASTC_10x5_SRGB_BLOCK: u32 = 174;
pub const FORMAT_ASTC_10x6_UNORM_BLOCK: u32 = 175;
pub const FORMAT_ASTC_10x6_SRGB_BLOCK: u32 = 176;
pub const FORMAT_ASTC_10x8_UNORM_BLOCK: u32 = 177;
pub const FORMAT_ASTC_10x8_SRGB_BLOCK: u32 = 178;
pub const FORMAT_ASTC_10x10_UNORM_BLOCK: u32 = 179;
pub const FORMAT_ASTC_10x10_SRGB_BLOCK: u32 = 180;
pub const FORMAT_ASTC_12x10_UNORM_BLOCK: u32 = 181;
pub const FORMAT_ASTC_12x10_SRGB_BLOCK: u32 = 182;
pub const FORMAT_ASTC_12x12_UNORM_BLOCK: u32 = 183;
pub const FORMAT_ASTC_12x12_SRGB_BLOCK: u32 = 184;
pub const FORMAT_G8B8G8R8_422_UNORM: u32 = 1000156000;
pub const FORMAT_B8G8R8G8_422_UNORM: u32 = 1000156001;
pub const FORMAT_G8_B8_R8_3PLANE_420_UNORM: u32 = 1000156002;
pub const FORMAT_G8_B8R8_2PLANE_420_UNORM: u32 = 1000156003;
pub const FORMAT_G8_B8_R8_3PLANE_422_UNORM: u32 = 1000156004;
pub const FORMAT_G8_B8R8_2PLANE_422_UNORM: u32 = 1000156005;
pub const FORMAT_G8_B8_R8_3PLANE_444_UNORM: u32 = 1000156006;
pub const FORMAT_R10X6_UNORM_PACK16: u32 = 1000156007;
pub const FORMAT_R10X6G10X6_UNORM_2PACK16: u32 = 1000156008;
pub const FORMAT_R10X6G10X6B10X6A10X6_UNORM_4PACK16: u32 = 1000156009;
pub const FORMAT_G10X6B10X6G10X6R10X6_422_UNORM_4PACK16: u32 = 1000156010;
pub const FORMAT_B10X6G10X6R10X6G10X6_422_UNORM_4PACK16: u32 = 1000156011;
pub const FORMAT_G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16: u32 = 1000156012;
pub const FORMAT_G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16: u32 = 1000156013;
pub const FORMAT_G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16: u32 = 1000156014;
pub const FORMAT_G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16: u32 = 1000156015;
pub const FORMAT_G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16: u32 = 1000156016;
pub const FORMAT_R12X4_UNORM_PACK16: u32 = 1000156017;
pub const FORMAT_R12X4G12X4_UNORM_2PACK16: u32 = 1000156018;
pub const FORMAT_R12X4G12X4B12X4A12X4_UNORM_4PACK16: u32 = 1000156019;
pub const FORMAT_G12X4B12X4G12X4R12X4_422_UNORM_4PACK16: u32 = 1000156020;
pub const FORMAT_B12X4G12X4R12X4G12X4_422_UNORM_4PACK16: u32 = 1000156021;
pub const FORMAT_G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16: u32 = 1000156022;
pub const FORMAT_G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16: u32 = 1000156023;
pub const FORMAT_G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16: u32 = 1000156024;
pub const FORMAT_G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16: u32 = 1000156025;
pub const FORMAT_G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16: u32 = 1000156026;
pub const FORMAT_G16B16G16R16_422_UNORM: u32 = 1000156027;
pub const FORMAT_B16G16R16G16_422_UNORM: u32 = 1000156028;
pub const FORMAT_G16_B16_R16_3PLANE_420_UNORM: u32 = 1000156029;
pub const FORMAT_G16_B16R16_2PLANE_420_UNORM: u32 = 1000156030;
pub const FORMAT_G16_B16_R16_3PLANE_422_UNORM: u32 = 1000156031;
pub const FORMAT_G16_B16R16_2PLANE_422_UNORM: u32 = 1000156032;
pub const FORMAT_G16_B16_R16_3PLANE_444_UNORM: u32 = 1000156033;
pub const FORMAT_G8_B8R8_2PLANE_444_UNORM: u32 = 1000330000;
pub const FORMAT_G10X6_B10X6R10X6_2PLANE_444_UNORM_3PACK16: u32 = 1000330001;
pub const FORMAT_G12X4_B12X4R12X4_2PLANE_444_UNORM_3PACK16: u32 = 1000330002;
pub const FORMAT_G16_B16R16_2PLANE_444_UNORM: u32 = 1000330003;
pub const FORMAT_A4R4G4B4_UNORM_PACK16: u32 = 1000340000;
pub const FORMAT_A4B4G4R4_UNORM_PACK16: u32 = 1000340001;
pub const FORMAT_ASTC_4x4_SFLOAT_BLOCK: u32 = 1000066000;
pub const FORMAT_ASTC_5x4_SFLOAT_BLOCK: u32 = 1000066001;
pub const FORMAT_ASTC_5x5_SFLOAT_BLOCK: u32 = 1000066002;
pub const FORMAT_ASTC_6x5_SFLOAT_BLOCK: u32 = 1000066003;
pub const FORMAT_ASTC_6x6_SFLOAT_BLOCK: u32 = 1000066004;
pub const FORMAT_ASTC_8x5_SFLOAT_BLOCK: u32 = 1000066005;
pub const FORMAT_ASTC_8x6_SFLOAT_BLOCK: u32 = 1000066006;
pub const FORMAT_ASTC_8x8_SFLOAT_BLOCK: u32 = 1000066007;
pub const FORMAT_ASTC_10x5_SFLOAT_BLOCK: u32 = 1000066008;
pub const FORMAT_ASTC_10x6_SFLOAT_BLOCK: u32 = 1000066009;
pub const FORMAT_ASTC_10x8_SFLOAT_BLOCK: u32 = 1000066010;
pub const FORMAT_ASTC_10x10_SFLOAT_BLOCK: u32 = 1000066011;
pub const FORMAT_ASTC_12x10_SFLOAT_BLOCK: u32 = 1000066012;
pub const FORMAT_ASTC_12x12_SFLOAT_BLOCK: u32 = 1000066013;
pub const FORMAT_A1B5G5R5_UNORM_PACK16: u32 = 1000470000;
pub const FORMAT_A8_UNORM: u32 = 1000470001;
pub const FORMAT_PVRTC1_2BPP_UNORM_BLOCK_IMG: u32 = 1000054000;
pub const FORMAT_PVRTC1_4BPP_UNORM_BLOCK_IMG: u32 = 1000054001;
pub const FORMAT_PVRTC2_2BPP_UNORM_BLOCK_IMG: u32 = 1000054002;
pub const FORMAT_PVRTC2_4BPP_UNORM_BLOCK_IMG: u32 = 1000054003;
pub const FORMAT_PVRTC1_2BPP_SRGB_BLOCK_IMG: u32 = 1000054004;
pub const FORMAT_PVRTC1_4BPP_SRGB_BLOCK_IMG: u32 = 1000054005;
pub const FORMAT_PVRTC2_2BPP_SRGB_BLOCK_IMG: u32 = 1000054006;
pub const FORMAT_PVRTC2_4BPP_SRGB_BLOCK_IMG: u32 = 1000054007;
pub const FORMAT_ASTC_3x3x3_UNORM_BLOCK_EXT: u32 = 1000288000;
pub const FORMAT_ASTC_3x3x3_SRGB_BLOCK_EXT: u32 = 1000288001;
pub const FORMAT_ASTC_3x3x3_SFLOAT_BLOCK_EXT: u32 = 1000288002;
pub const FORMAT_ASTC_4x3x3_UNORM_BLOCK_EXT: u32 = 1000288003;
pub const FORMAT_ASTC_4x3x3_SRGB_BLOCK_EXT: u32 = 1000288004;
pub const FORMAT_ASTC_4x3x3_SFLOAT_BLOCK_EXT: u32 = 1000288005;
pub const FORMAT_ASTC_4x4x3_UNORM_BLOCK_EXT: u32 = 1000288006;
pub const FORMAT_ASTC_4x4x3_SRGB_BLOCK_EXT: u32 = 1000288007;
pub const FORMAT_ASTC_4x4x3_SFLOAT_BLOCK_EXT: u32 = 1000288008;
pub const FORMAT_ASTC_4x4x4_UNORM_BLOCK_EXT: u32 = 1000288009;
pub const FORMAT_ASTC_4x4x4_SRGB_BLOCK_EXT: u32 = 1000288010;
pub const FORMAT_ASTC_4x4x4_SFLOAT_BLOCK_EXT: u32 = 1000288011;
pub const FORMAT_ASTC_5x4x4_UNORM_BLOCK_EXT: u32 = 1000288012;
pub const FORMAT_ASTC_5x4x4_SRGB_BLOCK_EXT: u32 = 1000288013;
pub const FORMAT_ASTC_5x4x4_SFLOAT_BLOCK_EXT: u32 = 1000288014;
pub const FORMAT_ASTC_5x5x4_UNORM_BLOCK_EXT: u32 = 1000288015;
pub const FORMAT_ASTC_5x5x4_SRGB_BLOCK_EXT: u32 = 1000288016;
pub const FORMAT_ASTC_5x5x4_SFLOAT_BLOCK_EXT: u32 = 1000288017;
pub const FORMAT_ASTC_5x5x5_UNORM_BLOCK_EXT: u32 = 1000288018;
pub const FORMAT_ASTC_5x5x5_SRGB_BLOCK_EXT: u32 = 1000288019;
pub const FORMAT_ASTC_5x5x5_SFLOAT_BLOCK_EXT: u32 = 1000288020;
pub const FORMAT_ASTC_6x5x5_UNORM_BLOCK_EXT: u32 = 1000288021;
pub const FORMAT_ASTC_6x5x5_SRGB_BLOCK_EXT: u32 = 1000288022;
pub const FORMAT_ASTC_6x5x5_SFLOAT_BLOCK_EXT: u32 = 1000288023;
pub const FORMAT_ASTC_6x6x5_UNORM_BLOCK_EXT: u32 = 1000288024;
pub const FORMAT_ASTC_6x6x5_SRGB_BLOCK_EXT: u32 = 1000288025;
pub const FORMAT_ASTC_6x6x5_SFLOAT_BLOCK_EXT: u32 = 1000288026;
pub const FORMAT_ASTC_6x6x6_UNORM_BLOCK_EXT: u32 = 1000288027;
pub const FORMAT_ASTC_6x6x6_SRGB_BLOCK_EXT: u32 = 1000288028;
pub const FORMAT_ASTC_6x6x6_SFLOAT_BLOCK_EXT: u32 = 1000288029;
pub const FORMAT_R8_BOOL_ARM: u32 = 1000460000;
pub const FORMAT_R16_SFLOAT_FPENCODING_BFLOAT16_ARM: u32 = 1000460001;
pub const FORMAT_R8_SFLOAT_FPENCODING_FLOAT8E4M3_ARM: u32 = 1000460002;
pub const FORMAT_R8_SFLOAT_FPENCODING_FLOAT8E5M2_ARM: u32 = 1000460003;
pub const FORMAT_R16G16_SFIXED5_NV: u32 = 1000464000;
pub const FORMAT_R10X6_UINT_PACK16_ARM: u32 = 1000609000;
pub const FORMAT_R10X6G10X6_UINT_2PACK16_ARM: u32 = 1000609001;
pub const FORMAT_R10X6G10X6B10X6A10X6_UINT_4PACK16_ARM: u32 = 1000609002;
pub const FORMAT_R12X4_UINT_PACK16_ARM: u32 = 1000609003;
pub const FORMAT_R12X4G12X4_UINT_2PACK16_ARM: u32 = 1000609004;
pub const FORMAT_R12X4G12X4B12X4A12X4_UINT_4PACK16_ARM: u32 = 1000609005;
pub const FORMAT_R14X2_UINT_PACK16_ARM: u32 = 1000609006;
pub const FORMAT_R14X2G14X2_UINT_2PACK16_ARM: u32 = 1000609007;
pub const FORMAT_R14X2G14X2B14X2A14X2_UINT_4PACK16_ARM: u32 = 1000609008;
pub const FORMAT_R14X2_UNORM_PACK16_ARM: u32 = 1000609009;
pub const FORMAT_R14X2G14X2_UNORM_2PACK16_ARM: u32 = 1000609010;
pub const FORMAT_R14X2G14X2B14X2A14X2_UNORM_4PACK16_ARM: u32 = 1000609011;
pub const FORMAT_G14X2_B14X2R14X2_2PLANE_420_UNORM_3PACK16_ARM: u32 = 1000609012;
pub const FORMAT_G14X2_B14X2R14X2_2PLANE_422_UNORM_3PACK16_ARM: u32 = 1000609013;
pub const FRONT_FACE_COUNTER_CLOCKWISE: u32 = 0;
pub const FRONT_FACE_CLOCKWISE: u32 = 1;
pub const GEOMETRY_OPAQUE_BIT_KHR: u32 = 1;
pub const GEOMETRY_NO_DUPLICATE_ANY_HIT_INVOCATION_BIT_KHR: u32 = 2;
pub const GEOMETRY_TYPE_TRIANGLES_KHR: u32 = 0;
pub const GEOMETRY_TYPE_AABBS_KHR: u32 = 1;
pub const GEOMETRY_TYPE_INSTANCES_KHR: u32 = 2;
pub const GEOMETRY_TYPE_SPHERES_NV: u32 = 1000429004;
pub const GEOMETRY_TYPE_LINEAR_SWEPT_SPHERES_NV: u32 = 1000429005;
pub const GEOMETRY_TYPE_DENSE_GEOMETRY_FORMAT_TRIANGLES_AMDX: u32 = 1000478000;
pub const GEOMETRY_TYPE_MICROMAP_KHR: u32 = 1000623000;
pub const IMAGE_ASPECT_COLOR_BIT: u32 = 1;
pub const IMAGE_ASPECT_DEPTH_BIT: u32 = 2;
pub const IMAGE_ASPECT_STENCIL_BIT: u32 = 4;
pub const IMAGE_ASPECT_METADATA_BIT: u32 = 8;
pub const IMAGE_ASPECT_PLANE_0_BIT: u32 = 16;
pub const IMAGE_ASPECT_PLANE_1_BIT: u32 = 32;
pub const IMAGE_ASPECT_PLANE_2_BIT: u32 = 64;
pub const IMAGE_ASPECT_NONE: u32 = 0;
pub const IMAGE_ASPECT_MEMORY_PLANE_0_BIT_EXT: u32 = 128;
pub const IMAGE_ASPECT_MEMORY_PLANE_1_BIT_EXT: u32 = 256;
pub const IMAGE_ASPECT_MEMORY_PLANE_2_BIT_EXT: u32 = 512;
pub const IMAGE_ASPECT_MEMORY_PLANE_3_BIT_EXT: u32 = 1024;
pub const IMAGE_CREATE_SPARSE_BINDING_BIT: u32 = 1;
pub const IMAGE_CREATE_SPARSE_RESIDENCY_BIT: u32 = 2;
pub const IMAGE_CREATE_SPARSE_ALIASED_BIT: u32 = 4;
pub const IMAGE_CREATE_MUTABLE_FORMAT_BIT: u32 = 8;
pub const IMAGE_CREATE_CUBE_COMPATIBLE_BIT: u32 = 16;
pub const IMAGE_CREATE_ALIAS_BIT: u32 = 1024;
pub const IMAGE_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT: u32 = 64;
pub const IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT: u32 = 32;
pub const IMAGE_CREATE_BLOCK_TEXEL_VIEW_COMPATIBLE_BIT: u32 = 128;
pub const IMAGE_CREATE_EXTENDED_USAGE_BIT: u32 = 256;
pub const IMAGE_CREATE_PROTECTED_BIT: u32 = 2048;
pub const IMAGE_CREATE_DISJOINT_BIT: u32 = 512;
pub const IMAGE_CREATE_CORNER_SAMPLED_BIT_NV: u32 = 8192;
pub const IMAGE_CREATE_DESCRIPTOR_HEAP_CAPTURE_REPLAY_BIT_EXT: u32 = 65536;
pub const IMAGE_CREATE_SAMPLE_LOCATIONS_COMPATIBLE_DEPTH_BIT_EXT: u32 = 4096;
pub const IMAGE_CREATE_SUBSAMPLED_BIT_EXT: u32 = 16384;
pub const IMAGE_CREATE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_BIT_EXT: u32 = 262144;
pub const IMAGE_CREATE_2D_VIEW_COMPATIBLE_BIT_EXT: u32 = 131072;
pub const IMAGE_CREATE_VIDEO_PROFILE_INDEPENDENT_BIT_KHR: u32 = 1048576;
pub const IMAGE_CREATE_FRAGMENT_DENSITY_MAP_OFFSET_BIT_EXT: u32 = 32768;
pub const IMAGE_CREATE_ALIAS_SINGLE_LAYER_DESCRIPTOR_BIT_KHR: u32 = 4194304;
pub const IMAGE_LAYOUT_UNDEFINED: u32 = 0;
pub const IMAGE_LAYOUT_GENERAL: u32 = 1;
pub const IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL: u32 = 2;
pub const IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL: u32 = 3;
pub const IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL: u32 = 4;
pub const IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL: u32 = 5;
pub const IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL: u32 = 6;
pub const IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: u32 = 7;
pub const IMAGE_LAYOUT_PREINITIALIZED: u32 = 8;
pub const IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL: u32 = 1000117000;
pub const IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL: u32 = 1000117001;
pub const IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL: u32 = 1000241000;
pub const IMAGE_LAYOUT_DEPTH_READ_ONLY_OPTIMAL: u32 = 1000241001;
pub const IMAGE_LAYOUT_STENCIL_ATTACHMENT_OPTIMAL: u32 = 1000241002;
pub const IMAGE_LAYOUT_STENCIL_READ_ONLY_OPTIMAL: u32 = 1000241003;
pub const IMAGE_LAYOUT_READ_ONLY_OPTIMAL: u32 = 1000314000;
pub const IMAGE_LAYOUT_ATTACHMENT_OPTIMAL: u32 = 1000314001;
pub const IMAGE_LAYOUT_RENDERING_LOCAL_READ: u32 = 1000232000;
pub const IMAGE_LAYOUT_PRESENT_SRC_KHR: u32 = 1000001002;
pub const IMAGE_LAYOUT_VIDEO_DECODE_DST_KHR: u32 = 1000024000;
pub const IMAGE_LAYOUT_VIDEO_DECODE_SRC_KHR: u32 = 1000024001;
pub const IMAGE_LAYOUT_VIDEO_DECODE_DPB_KHR: u32 = 1000024002;
pub const IMAGE_LAYOUT_SHARED_PRESENT_KHR: u32 = 1000111000;
pub const IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT: u32 = 1000218000;
pub const IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR: u32 = 1000164003;
pub const IMAGE_LAYOUT_VIDEO_ENCODE_DST_KHR: u32 = 1000299000;
pub const IMAGE_LAYOUT_VIDEO_ENCODE_SRC_KHR: u32 = 1000299001;
pub const IMAGE_LAYOUT_VIDEO_ENCODE_DPB_KHR: u32 = 1000299002;
pub const IMAGE_LAYOUT_ATTACHMENT_FEEDBACK_LOOP_OPTIMAL_EXT: u32 = 1000339000;
pub const IMAGE_LAYOUT_TENSOR_ALIASING_ARM: u32 = 1000460000;
pub const IMAGE_LAYOUT_VIDEO_ENCODE_QUANTIZATION_MAP_KHR: u32 = 1000553000;
pub const IMAGE_LAYOUT_ZERO_INITIALIZED_EXT: u32 = 1000620000;
pub const IMAGE_TILING_OPTIMAL: u32 = 0;
pub const IMAGE_TILING_LINEAR: u32 = 1;
pub const IMAGE_TILING_DRM_FORMAT_MODIFIER_EXT: u32 = 1000158000;
pub const IMAGE_TYPE_1D: u32 = 0;
pub const IMAGE_TYPE_2D: u32 = 1;
pub const IMAGE_TYPE_3D: u32 = 2;
pub const IMAGE_USAGE_TRANSFER_SRC_BIT: u32 = 1;
pub const IMAGE_USAGE_TRANSFER_DST_BIT: u32 = 2;
pub const IMAGE_USAGE_SAMPLED_BIT: u32 = 4;
pub const IMAGE_USAGE_STORAGE_BIT: u32 = 8;
pub const IMAGE_USAGE_COLOR_ATTACHMENT_BIT: u32 = 16;
pub const IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT: u32 = 32;
pub const IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT: u32 = 64;
pub const IMAGE_USAGE_INPUT_ATTACHMENT_BIT: u32 = 128;
pub const IMAGE_USAGE_HOST_TRANSFER_BIT: u32 = 4194304;
pub const IMAGE_USAGE_VIDEO_DECODE_DST_BIT_KHR: u32 = 1024;
pub const IMAGE_USAGE_VIDEO_DECODE_SRC_BIT_KHR: u32 = 2048;
pub const IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR: u32 = 4096;
pub const IMAGE_USAGE_FRAGMENT_DENSITY_MAP_BIT_EXT: u32 = 512;
pub const IMAGE_USAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR: u32 = 256;
pub const IMAGE_USAGE_VIDEO_ENCODE_DST_BIT_KHR: u32 = 8192;
pub const IMAGE_USAGE_VIDEO_ENCODE_SRC_BIT_KHR: u32 = 16384;
pub const IMAGE_USAGE_VIDEO_ENCODE_DPB_BIT_KHR: u32 = 32768;
pub const IMAGE_USAGE_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT: u32 = 524288;
pub const IMAGE_USAGE_INVOCATION_MASK_BIT_HUAWEI: u32 = 262144;
pub const IMAGE_USAGE_SAMPLE_WEIGHT_BIT_QCOM: u32 = 1048576;
pub const IMAGE_USAGE_SAMPLE_BLOCK_MATCH_BIT_QCOM: u32 = 2097152;
pub const IMAGE_USAGE_TENSOR_ALIASING_BIT_ARM: u32 = 8388608;
pub const IMAGE_USAGE_TILE_MEMORY_BIT_QCOM: u32 = 134217728;
pub const IMAGE_USAGE_VIDEO_ENCODE_QUANTIZATION_DELTA_MAP_BIT_KHR: u32 = 33554432;
pub const IMAGE_USAGE_VIDEO_ENCODE_EMPHASIS_MAP_BIT_KHR: u32 = 67108864;
pub const IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DYNAMIC_BIT_EXT: u32 = 1;
pub const IMAGE_VIEW_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT: u32 = 4;
pub const IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DEFERRED_BIT_EXT: u32 = 2;
pub const IMAGE_VIEW_TYPE_1D: u32 = 0;
pub const IMAGE_VIEW_TYPE_2D: u32 = 1;
pub const IMAGE_VIEW_TYPE_3D: u32 = 2;
pub const IMAGE_VIEW_TYPE_CUBE: u32 = 3;
pub const IMAGE_VIEW_TYPE_1D_ARRAY: u32 = 4;
pub const IMAGE_VIEW_TYPE_2D_ARRAY: u32 = 5;
pub const IMAGE_VIEW_TYPE_CUBE_ARRAY: u32 = 6;
pub const INDEX_TYPE_UINT16: u32 = 0;
pub const INDEX_TYPE_UINT32: u32 = 1;
pub const INDEX_TYPE_UINT8: u32 = 1000265000;
pub const INDEX_TYPE_NONE_KHR: u32 = 1000165000;
pub const INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR: u32 = 1;
pub const LOGIC_OP_CLEAR: u32 = 0;
pub const LOGIC_OP_AND: u32 = 1;
pub const LOGIC_OP_AND_REVERSE: u32 = 2;
pub const LOGIC_OP_COPY: u32 = 3;
pub const LOGIC_OP_AND_INVERTED: u32 = 4;
pub const LOGIC_OP_NO_OP: u32 = 5;
pub const LOGIC_OP_XOR: u32 = 6;
pub const LOGIC_OP_OR: u32 = 7;
pub const LOGIC_OP_NOR: u32 = 8;
pub const LOGIC_OP_EQUIVALENT: u32 = 9;
pub const LOGIC_OP_INVERT: u32 = 10;
pub const LOGIC_OP_OR_REVERSE: u32 = 11;
pub const LOGIC_OP_COPY_INVERTED: u32 = 12;
pub const LOGIC_OP_OR_INVERTED: u32 = 13;
pub const LOGIC_OP_NAND: u32 = 14;
pub const LOGIC_OP_SET: u32 = 15;
pub const MEMORY_ALLOCATE_DEVICE_MASK_BIT: u32 = 1;
pub const MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT: u32 = 2;
pub const MEMORY_ALLOCATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT: u32 = 4;
pub const MEMORY_ALLOCATE_ZERO_INITIALIZE_BIT_EXT: u32 = 8;
pub const MEMORY_HEAP_DEVICE_LOCAL_BIT: u32 = 1;
pub const MEMORY_HEAP_MULTI_INSTANCE_BIT: u32 = 2;
pub const MEMORY_HEAP_TILE_MEMORY_BIT_QCOM: u32 = 8;
pub const MEMORY_MAP_PLACED_BIT_EXT: u32 = 1;
pub const MEMORY_PROPERTY_DEVICE_LOCAL_BIT: u32 = 1;
pub const MEMORY_PROPERTY_HOST_VISIBLE_BIT: u32 = 2;
pub const MEMORY_PROPERTY_HOST_COHERENT_BIT: u32 = 4;
pub const MEMORY_PROPERTY_HOST_CACHED_BIT: u32 = 8;
pub const MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT: u32 = 16;
pub const MEMORY_PROPERTY_PROTECTED_BIT: u32 = 32;
pub const MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD: u32 = 64;
pub const MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD: u32 = 128;
pub const MEMORY_PROPERTY_RDMA_CAPABLE_BIT_NV: u32 = 256;
pub const PHYSICAL_DEVICE_TYPE_OTHER: u32 = 0;
pub const PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU: u32 = 1;
pub const PHYSICAL_DEVICE_TYPE_DISCRETE_GPU: u32 = 2;
pub const PHYSICAL_DEVICE_TYPE_VIRTUAL_GPU: u32 = 3;
pub const PHYSICAL_DEVICE_TYPE_CPU: u32 = 4;
pub const PIPELINE_BIND_POINT_GRAPHICS: u32 = 0;
pub const PIPELINE_BIND_POINT_COMPUTE: u32 = 1;
pub const PIPELINE_BIND_POINT_EXECUTION_GRAPH_AMDX: u32 = 1000134000;
pub const PIPELINE_BIND_POINT_RAY_TRACING_KHR: u32 = 1000165000;
pub const PIPELINE_BIND_POINT_SUBPASS_SHADING_HUAWEI: u32 = 1000369003;
pub const PIPELINE_BIND_POINT_DATA_GRAPH_ARM: u32 = 1000507000;
pub const PIPELINE_CACHE_CREATE_EXTERNALLY_SYNCHRONIZED_BIT: u32 = 1;
pub const PIPELINE_CACHE_CREATE_INTERNALLY_SYNCHRONIZED_MERGE_BIT_KHR: u32 = 8;
pub const PIPELINE_COLOR_BLEND_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_BIT_EXT: u32 = 1;
pub const PIPELINE_CREATE_DISABLE_OPTIMIZATION_BIT: u32 = 1;
pub const PIPELINE_CREATE_ALLOW_DERIVATIVES_BIT: u32 = 2;
pub const PIPELINE_CREATE_DERIVATIVE_BIT: u32 = 4;
pub const PIPELINE_CREATE_DISPATCH_BASE_BIT: u32 = 16;
pub const PIPELINE_CREATE_VIEW_INDEX_FROM_DEVICE_INDEX_BIT: u32 = 8;
pub const PIPELINE_CREATE_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT: u32 = 256;
pub const PIPELINE_CREATE_EARLY_RETURN_ON_FAILURE_BIT: u32 = 512;
pub const PIPELINE_CREATE_NO_PROTECTED_ACCESS_BIT: u32 = 134217728;
pub const PIPELINE_CREATE_PROTECTED_ACCESS_ONLY_BIT: u32 = 1073741824;
pub const PIPELINE_CREATE_RAY_TRACING_NO_NULL_ANY_HIT_SHADERS_BIT_KHR: u32 = 16384;
pub const PIPELINE_CREATE_RAY_TRACING_NO_NULL_CLOSEST_HIT_SHADERS_BIT_KHR: u32 = 32768;
pub const PIPELINE_CREATE_RAY_TRACING_NO_NULL_MISS_SHADERS_BIT_KHR: u32 = 65536;
pub const PIPELINE_CREATE_RAY_TRACING_NO_NULL_INTERSECTION_SHADERS_BIT_KHR: u32 = 131072;
pub const PIPELINE_CREATE_RAY_TRACING_SKIP_TRIANGLES_BIT_KHR: u32 = 4096;
pub const PIPELINE_CREATE_RAY_TRACING_SKIP_AABBS_BIT_KHR: u32 = 8192;
pub const PIPELINE_CREATE_RAY_TRACING_SHADER_GROUP_HANDLE_CAPTURE_REPLAY_BIT_KHR: u32 = 524288;
pub const PIPELINE_CREATE_DEFER_COMPILE_BIT_NV: u32 = 32;
pub const PIPELINE_CREATE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT: u32 = 4194304;
pub const PIPELINE_CREATE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR: u32 = 2097152;
pub const PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR: u32 = 64;
pub const PIPELINE_CREATE_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR: u32 = 128;
pub const PIPELINE_CREATE_INDIRECT_BINDABLE_BIT_NV: u32 = 262144;
pub const PIPELINE_CREATE_LIBRARY_BIT_KHR: u32 = 2048;
pub const PIPELINE_CREATE_DESCRIPTOR_BUFFER_BIT_EXT: u32 = 536870912;
pub const PIPELINE_CREATE_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT: u32 = 8388608;
pub const PIPELINE_CREATE_LINK_TIME_OPTIMIZATION_BIT_EXT: u32 = 1024;
pub const PIPELINE_CREATE_RAY_TRACING_ALLOW_MOTION_BIT_NV: u32 = 1048576;
pub const PIPELINE_CREATE_COLOR_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT: u32 = 33554432;
pub const PIPELINE_CREATE_DEPTH_STENCIL_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT: u32 = 67108864;
pub const PIPELINE_CREATE_RAY_TRACING_DISPLACEMENT_MICROMAP_BIT_NV: u32 = 268435456;
pub const PIPELINE_CREATE_RAY_TRACING_OPACITY_MICROMAP_BIT_KHR: u32 = 16777216;
pub const PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_EXT: u32 = 1;
pub const PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_EXT: u32 = 2;
pub const PIPELINE_LAYOUT_CREATE_INDEPENDENT_SETS_BIT_EXT: u32 = 2;
pub const PIPELINE_LAYOUT_CREATE_NO_TASK_SHADER_BIT_KHR: u32 = 4;
pub const PIPELINE_SHADER_STAGE_CREATE_ALLOW_VARYING_SUBGROUP_SIZE_BIT: u32 = 1;
pub const PIPELINE_SHADER_STAGE_CREATE_REQUIRE_FULL_SUBGROUPS_BIT: u32 = 2;
pub const PIPELINE_STAGE_2_NONE: u64 = 0;
pub const PIPELINE_STAGE_2_TOP_OF_PIPE_BIT: u64 = 1;
pub const PIPELINE_STAGE_2_DRAW_INDIRECT_BIT: u64 = 2;
pub const PIPELINE_STAGE_2_VERTEX_INPUT_BIT: u64 = 4;
pub const PIPELINE_STAGE_2_VERTEX_SHADER_BIT: u64 = 8;
pub const PIPELINE_STAGE_2_TESSELLATION_CONTROL_SHADER_BIT: u64 = 16;
pub const PIPELINE_STAGE_2_TESSELLATION_EVALUATION_SHADER_BIT: u64 = 32;
pub const PIPELINE_STAGE_2_GEOMETRY_SHADER_BIT: u64 = 64;
pub const PIPELINE_STAGE_2_FRAGMENT_SHADER_BIT: u64 = 128;
pub const PIPELINE_STAGE_2_EARLY_FRAGMENT_TESTS_BIT: u64 = 256;
pub const PIPELINE_STAGE_2_LATE_FRAGMENT_TESTS_BIT: u64 = 512;
pub const PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT: u64 = 1024;
pub const PIPELINE_STAGE_2_COMPUTE_SHADER_BIT: u64 = 2048;
pub const PIPELINE_STAGE_2_ALL_TRANSFER_BIT: u64 = 4096;
pub const PIPELINE_STAGE_2_BOTTOM_OF_PIPE_BIT: u64 = 8192;
pub const PIPELINE_STAGE_2_HOST_BIT: u64 = 16384;
pub const PIPELINE_STAGE_2_ALL_GRAPHICS_BIT: u64 = 32768;
pub const PIPELINE_STAGE_2_ALL_COMMANDS_BIT: u64 = 65536;
pub const PIPELINE_STAGE_2_COPY_BIT: u64 = 4294967296;
pub const PIPELINE_STAGE_2_RESOLVE_BIT: u64 = 8589934592;
pub const PIPELINE_STAGE_2_BLIT_BIT: u64 = 17179869184;
pub const PIPELINE_STAGE_2_CLEAR_BIT: u64 = 34359738368;
pub const PIPELINE_STAGE_2_INDEX_INPUT_BIT: u64 = 68719476736;
pub const PIPELINE_STAGE_2_VERTEX_ATTRIBUTE_INPUT_BIT: u64 = 137438953472;
pub const PIPELINE_STAGE_2_PRE_RASTERIZATION_SHADERS_BIT: u64 = 274877906944;
pub const PIPELINE_STAGE_2_VIDEO_DECODE_BIT_KHR: u64 = 67108864;
pub const PIPELINE_STAGE_2_VIDEO_ENCODE_BIT_KHR: u64 = 134217728;
pub const PIPELINE_STAGE_2_TRANSFORM_FEEDBACK_BIT_EXT: u64 = 16777216;
pub const PIPELINE_STAGE_2_CONDITIONAL_RENDERING_BIT_EXT: u64 = 262144;
pub const PIPELINE_STAGE_2_COMMAND_PREPROCESS_BIT_EXT: u64 = 131072;
pub const PIPELINE_STAGE_2_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR: u64 = 4194304;
pub const PIPELINE_STAGE_2_ACCELERATION_STRUCTURE_BUILD_BIT_KHR: u64 = 33554432;
pub const PIPELINE_STAGE_2_RAY_TRACING_SHADER_BIT_KHR: u64 = 2097152;
pub const PIPELINE_STAGE_2_FRAGMENT_DENSITY_PROCESS_BIT_EXT: u64 = 8388608;
pub const PIPELINE_STAGE_2_TASK_SHADER_BIT_EXT: u64 = 524288;
pub const PIPELINE_STAGE_2_MESH_SHADER_BIT_EXT: u64 = 1048576;
pub const PIPELINE_STAGE_2_SUBPASS_SHADER_BIT_HUAWEI: u64 = 549755813888;
pub const PIPELINE_STAGE_2_INVOCATION_MASK_BIT_HUAWEI: u64 = 1099511627776;
pub const PIPELINE_STAGE_2_ACCELERATION_STRUCTURE_COPY_BIT_KHR: u64 = 268435456;
pub const PIPELINE_STAGE_2_MICROMAP_BUILD_BIT_EXT: u64 = 1073741824;
pub const PIPELINE_STAGE_2_CLUSTER_CULLING_SHADER_BIT_HUAWEI: u64 = 2199023255552;
pub const PIPELINE_STAGE_2_OPTICAL_FLOW_BIT_NV: u64 = 536870912;
pub const PIPELINE_STAGE_2_CONVERT_COOPERATIVE_VECTOR_MATRIX_BIT_NV: u64 = 17592186044416;
pub const PIPELINE_STAGE_2_DATA_GRAPH_BIT_ARM: u64 = 4398046511104;
pub const PIPELINE_STAGE_2_COPY_INDIRECT_BIT_KHR: u64 = 70368744177664;
pub const PIPELINE_STAGE_2_MEMORY_DECOMPRESSION_BIT_EXT: u64 = 35184372088832;
pub const POLYGON_MODE_FILL: u32 = 0;
pub const POLYGON_MODE_LINE: u32 = 1;
pub const POLYGON_MODE_POINT: u32 = 2;
pub const POLYGON_MODE_FILL_RECTANGLE_NV: u32 = 1000153000;
pub const PRESENT_MODE_IMMEDIATE_KHR: u32 = 0;
pub const PRESENT_MODE_MAILBOX_KHR: u32 = 1;
pub const PRESENT_MODE_FIFO_KHR: u32 = 2;
pub const PRESENT_MODE_FIFO_RELAXED_KHR: u32 = 3;
pub const PRESENT_MODE_SHARED_DEMAND_REFRESH_KHR: u32 = 1000111000;
pub const PRESENT_MODE_SHARED_CONTINUOUS_REFRESH_KHR: u32 = 1000111001;
pub const PRESENT_MODE_FIFO_LATEST_READY_KHR: u32 = 1000361000;
pub const PRIMITIVE_TOPOLOGY_POINT_LIST: u32 = 0;
pub const PRIMITIVE_TOPOLOGY_LINE_LIST: u32 = 1;
pub const PRIMITIVE_TOPOLOGY_LINE_STRIP: u32 = 2;
pub const PRIMITIVE_TOPOLOGY_TRIANGLE_LIST: u32 = 3;
pub const PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP: u32 = 4;
pub const PRIMITIVE_TOPOLOGY_TRIANGLE_FAN: u32 = 5;
pub const PRIMITIVE_TOPOLOGY_LINE_LIST_WITH_ADJACENCY: u32 = 6;
pub const PRIMITIVE_TOPOLOGY_LINE_STRIP_WITH_ADJACENCY: u32 = 7;
pub const PRIMITIVE_TOPOLOGY_TRIANGLE_LIST_WITH_ADJACENCY: u32 = 8;
pub const PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP_WITH_ADJACENCY: u32 = 9;
pub const PRIMITIVE_TOPOLOGY_PATCH_LIST: u32 = 10;
pub const QUERY_CONTROL_PRECISE_BIT: u32 = 1;
pub const QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_VERTICES_BIT: u32 = 1;
pub const QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_PRIMITIVES_BIT: u32 = 2;
pub const QUERY_PIPELINE_STATISTIC_VERTEX_SHADER_INVOCATIONS_BIT: u32 = 4;
pub const QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_INVOCATIONS_BIT: u32 = 8;
pub const QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_PRIMITIVES_BIT: u32 = 16;
pub const QUERY_PIPELINE_STATISTIC_CLIPPING_INVOCATIONS_BIT: u32 = 32;
pub const QUERY_PIPELINE_STATISTIC_CLIPPING_PRIMITIVES_BIT: u32 = 64;
pub const QUERY_PIPELINE_STATISTIC_FRAGMENT_SHADER_INVOCATIONS_BIT: u32 = 128;
pub const QUERY_PIPELINE_STATISTIC_TESSELLATION_CONTROL_SHADER_PATCHES_BIT: u32 = 256;
pub const QUERY_PIPELINE_STATISTIC_TESSELLATION_EVALUATION_SHADER_INVOCATIONS_BIT: u32 = 512;
pub const QUERY_PIPELINE_STATISTIC_COMPUTE_SHADER_INVOCATIONS_BIT: u32 = 1024;
pub const QUERY_PIPELINE_STATISTIC_TASK_SHADER_INVOCATIONS_BIT_EXT: u32 = 2048;
pub const QUERY_PIPELINE_STATISTIC_MESH_SHADER_INVOCATIONS_BIT_EXT: u32 = 4096;
pub const QUERY_PIPELINE_STATISTIC_CLUSTER_CULLING_SHADER_INVOCATIONS_BIT_HUAWEI: u32 = 8192;
pub const QUERY_POOL_CREATE_RESET_BIT_KHR: u32 = 1;
pub const QUERY_RESULT_64_BIT: u32 = 1;
pub const QUERY_RESULT_WAIT_BIT: u32 = 2;
pub const QUERY_RESULT_WITH_AVAILABILITY_BIT: u32 = 4;
pub const QUERY_RESULT_PARTIAL_BIT: u32 = 8;
pub const QUERY_RESULT_WITH_STATUS_BIT_KHR: u32 = 16;
pub const QUERY_TYPE_OCCLUSION: u32 = 0;
pub const QUERY_TYPE_PIPELINE_STATISTICS: u32 = 1;
pub const QUERY_TYPE_TIMESTAMP: u32 = 2;
pub const QUERY_TYPE_RESULT_STATUS_ONLY_KHR: u32 = 1000023000;
pub const QUERY_TYPE_TRANSFORM_FEEDBACK_STREAM_EXT: u32 = 1000028004;
pub const QUERY_TYPE_PERFORMANCE_QUERY_KHR: u32 = 1000116000;
pub const QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR: u32 = 1000150000;
pub const QUERY_TYPE_ACCELERATION_STRUCTURE_SERIALIZATION_SIZE_KHR: u32 = 1000150001;
pub const QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_NV: u32 = 1000165000;
pub const QUERY_TYPE_TIME_ELAPSED_QCOM: u32 = 1000173000;
pub const QUERY_TYPE_PERFORMANCE_QUERY_INTEL: u32 = 1000210000;
pub const QUERY_TYPE_VIDEO_ENCODE_FEEDBACK_KHR: u32 = 1000299000;
pub const QUERY_TYPE_MESH_PRIMITIVES_GENERATED_EXT: u32 = 1000328000;
pub const QUERY_TYPE_PRIMITIVES_GENERATED_EXT: u32 = 1000382000;
pub const QUERY_TYPE_ACCELERATION_STRUCTURE_SERIALIZATION_BOTTOM_LEVEL_POINTERS_KHR: u32 = 1000386000;
pub const QUERY_TYPE_ACCELERATION_STRUCTURE_SIZE_KHR: u32 = 1000386001;
pub const QUERY_TYPE_MICROMAP_SERIALIZATION_SIZE_EXT: u32 = 1000396000;
pub const QUERY_TYPE_MICROMAP_COMPACTED_SIZE_EXT: u32 = 1000396001;
pub const QUEUE_GRAPHICS_BIT: u32 = 1;
pub const QUEUE_COMPUTE_BIT: u32 = 2;
pub const QUEUE_TRANSFER_BIT: u32 = 4;
pub const QUEUE_SPARSE_BINDING_BIT: u32 = 8;
pub const QUEUE_PROTECTED_BIT: u32 = 16;
pub const QUEUE_VIDEO_DECODE_BIT_KHR: u32 = 32;
pub const QUEUE_VIDEO_ENCODE_BIT_KHR: u32 = 64;
pub const QUEUE_OPTICAL_FLOW_BIT_NV: u32 = 256;
pub const QUEUE_DATA_GRAPH_BIT_ARM: u32 = 1024;
pub const RENDERING_CONTENTS_SECONDARY_COMMAND_BUFFERS_BIT: u32 = 1;
pub const RENDERING_SUSPENDING_BIT: u32 = 2;
pub const RENDERING_RESUMING_BIT: u32 = 4;
pub const RENDERING_ENABLE_LEGACY_DITHERING_BIT_EXT: u32 = 8;
pub const RENDERING_CONTENTS_INLINE_BIT_KHR: u32 = 16;
pub const RENDERING_PER_LAYER_FRAGMENT_DENSITY_BIT_VALVE: u32 = 32;
pub const RENDERING_FRAGMENT_REGION_BIT_EXT: u32 = 64;
pub const RENDERING_CUSTOM_RESOLVE_BIT_EXT: u32 = 128;
pub const RENDERING_LOCAL_READ_CONCURRENT_ACCESS_CONTROL_BIT_KHR: u32 = 256;
pub const RESOLVE_MODE_NONE: u32 = 0;
pub const RESOLVE_MODE_SAMPLE_ZERO_BIT: u32 = 1;
pub const RESOLVE_MODE_AVERAGE_BIT: u32 = 2;
pub const RESOLVE_MODE_MIN_BIT: u32 = 4;
pub const RESOLVE_MODE_MAX_BIT: u32 = 8;
pub const RESOLVE_MODE_EXTERNAL_FORMAT_DOWNSAMPLE_BIT_ANDROID: u32 = 16;
pub const RESOLVE_MODE_CUSTOM_BIT_EXT: u32 = 32;
pub const SUCCESS: i32 = 0;
pub const NOT_READY: i32 = 1;
pub const TIMEOUT: i32 = 2;
pub const EVENT_SET: i32 = 3;
pub const EVENT_RESET: i32 = 4;
pub const INCOMPLETE: i32 = 5;
pub const ERROR_OUT_OF_HOST_MEMORY: i32 = -1;
pub const ERROR_OUT_OF_DEVICE_MEMORY: i32 = -2;
pub const ERROR_INITIALIZATION_FAILED: i32 = -3;
pub const ERROR_DEVICE_LOST: i32 = -4;
pub const ERROR_MEMORY_MAP_FAILED: i32 = -5;
pub const ERROR_LAYER_NOT_PRESENT: i32 = -6;
pub const ERROR_EXTENSION_NOT_PRESENT: i32 = -7;
pub const ERROR_FEATURE_NOT_PRESENT: i32 = -8;
pub const ERROR_INCOMPATIBLE_DRIVER: i32 = -9;
pub const ERROR_TOO_MANY_OBJECTS: i32 = -10;
pub const ERROR_FORMAT_NOT_SUPPORTED: i32 = -11;
pub const ERROR_FRAGMENTED_POOL: i32 = -12;
pub const ERROR_UNKNOWN: i32 = -13;
pub const ERROR_VALIDATION_FAILED: i32 = -1000011001;
pub const ERROR_OUT_OF_POOL_MEMORY: i32 = -1000069000;
pub const ERROR_INVALID_EXTERNAL_HANDLE: i32 = -1000072003;
pub const ERROR_INVALID_OPAQUE_CAPTURE_ADDRESS: i32 = -1000257000;
pub const ERROR_FRAGMENTATION: i32 = -1000161000;
pub const PIPELINE_COMPILE_REQUIRED: i32 = 1000297000;
pub const ERROR_NOT_PERMITTED: i32 = -1000174001;
pub const ERROR_SURFACE_LOST_KHR: i32 = -1000000000;
pub const ERROR_NATIVE_WINDOW_IN_USE_KHR: i32 = -1000000001;
pub const SUBOPTIMAL_KHR: i32 = 1000001003;
pub const ERROR_OUT_OF_DATE_KHR: i32 = -1000001004;
pub const ERROR_INCOMPATIBLE_DISPLAY_KHR: i32 = -1000003001;
pub const ERROR_INVALID_SHADER_NV: i32 = -1000012000;
pub const ERROR_IMAGE_USAGE_NOT_SUPPORTED_KHR: i32 = -1000023000;
pub const ERROR_VIDEO_PICTURE_LAYOUT_NOT_SUPPORTED_KHR: i32 = -1000023001;
pub const ERROR_VIDEO_PROFILE_OPERATION_NOT_SUPPORTED_KHR: i32 = -1000023002;
pub const ERROR_VIDEO_PROFILE_FORMAT_NOT_SUPPORTED_KHR: i32 = -1000023003;
pub const ERROR_VIDEO_PROFILE_CODEC_NOT_SUPPORTED_KHR: i32 = -1000023004;
pub const ERROR_VIDEO_STD_VERSION_NOT_SUPPORTED_KHR: i32 = -1000023005;
pub const ERROR_INVALID_DRM_FORMAT_MODIFIER_PLANE_LAYOUT_EXT: i32 = -1000158000;
pub const ERROR_PRESENT_TIMING_QUEUE_FULL_EXT: i32 = -1000208000;
pub const ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT: i32 = -1000255000;
pub const THREAD_IDLE_KHR: i32 = 1000268000;
pub const THREAD_DONE_KHR: i32 = 1000268001;
pub const OPERATION_DEFERRED_KHR: i32 = 1000268002;
pub const OPERATION_NOT_DEFERRED_KHR: i32 = 1000268003;
pub const ERROR_INVALID_VIDEO_STD_PARAMETERS_KHR: i32 = -1000299000;
pub const ERROR_COMPRESSION_EXHAUSTED_EXT: i32 = -1000338000;
pub const INCOMPATIBLE_SHADER_BINARY_EXT: i32 = 1000482000;
pub const PIPELINE_BINARY_MISSING_KHR: i32 = 1000483000;
pub const ERROR_NOT_ENOUGH_SPACE_KHR: i32 = -1000483000;
pub const SAMPLE_COUNT_1_BIT: u32 = 1;
pub const SAMPLE_COUNT_2_BIT: u32 = 2;
pub const SAMPLE_COUNT_4_BIT: u32 = 4;
pub const SAMPLE_COUNT_8_BIT: u32 = 8;
pub const SAMPLE_COUNT_16_BIT: u32 = 16;
pub const SAMPLE_COUNT_32_BIT: u32 = 32;
pub const SAMPLE_COUNT_64_BIT: u32 = 64;
pub const SAMPLER_ADDRESS_MODE_REPEAT: u32 = 0;
pub const SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT: u32 = 1;
pub const SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE: u32 = 2;
pub const SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER: u32 = 3;
pub const SAMPLER_ADDRESS_MODE_MIRROR_CLAMP_TO_EDGE: u32 = 4;
pub const SAMPLER_CREATE_SUBSAMPLED_BIT_EXT: u32 = 1;
pub const SAMPLER_CREATE_SUBSAMPLED_COARSE_RECONSTRUCTION_BIT_EXT: u32 = 2;
pub const SAMPLER_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT: u32 = 8;
pub const SAMPLER_CREATE_NON_SEAMLESS_CUBE_MAP_BIT_EXT: u32 = 4;
pub const SAMPLER_CREATE_IMAGE_PROCESSING_BIT_QCOM: u32 = 16;
pub const SAMPLER_MIPMAP_MODE_NEAREST: u32 = 0;
pub const SAMPLER_MIPMAP_MODE_LINEAR: u32 = 1;
pub const SEMAPHORE_TYPE_BINARY: u32 = 0;
pub const SEMAPHORE_TYPE_TIMELINE: u32 = 1;
pub const SHADER_STAGE_VERTEX_BIT: u32 = 1;
pub const SHADER_STAGE_TESSELLATION_CONTROL_BIT: u32 = 2;
pub const SHADER_STAGE_TESSELLATION_EVALUATION_BIT: u32 = 4;
pub const SHADER_STAGE_GEOMETRY_BIT: u32 = 8;
pub const SHADER_STAGE_FRAGMENT_BIT: u32 = 16;
pub const SHADER_STAGE_COMPUTE_BIT: u32 = 32;
pub const SHADER_STAGE_ALL_GRAPHICS: u32 = 31;
pub const SHADER_STAGE_ALL: u32 = 2147483647;
pub const SHADER_STAGE_RAYGEN_BIT_KHR: u32 = 256;
pub const SHADER_STAGE_ANY_HIT_BIT_KHR: u32 = 512;
pub const SHADER_STAGE_CLOSEST_HIT_BIT_KHR: u32 = 1024;
pub const SHADER_STAGE_MISS_BIT_KHR: u32 = 2048;
pub const SHADER_STAGE_INTERSECTION_BIT_KHR: u32 = 4096;
pub const SHADER_STAGE_CALLABLE_BIT_KHR: u32 = 8192;
pub const SHADER_STAGE_TASK_BIT_EXT: u32 = 64;
pub const SHADER_STAGE_MESH_BIT_EXT: u32 = 128;
pub const SHADER_STAGE_SUBPASS_SHADING_BIT_HUAWEI: u32 = 16384;
pub const SHADER_STAGE_CLUSTER_CULLING_BIT_HUAWEI: u32 = 524288;
pub const SHARING_MODE_EXCLUSIVE: u32 = 0;
pub const SHARING_MODE_CONCURRENT: u32 = 1;
pub const SPARSE_MEMORY_BIND_METADATA_BIT: u32 = 1;
pub const STENCIL_FACE_FRONT_BIT: u32 = 1;
pub const STENCIL_FACE_BACK_BIT: u32 = 2;
pub const STENCIL_FACE_FRONT_AND_BACK: u32 = 3;
pub const STENCIL_OP_KEEP: u32 = 0;
pub const STENCIL_OP_ZERO: u32 = 1;
pub const STENCIL_OP_REPLACE: u32 = 2;
pub const STENCIL_OP_INCREMENT_AND_CLAMP: u32 = 3;
pub const STENCIL_OP_DECREMENT_AND_CLAMP: u32 = 4;
pub const STENCIL_OP_INVERT: u32 = 5;
pub const STENCIL_OP_INCREMENT_AND_WRAP: u32 = 6;
pub const STENCIL_OP_DECREMENT_AND_WRAP: u32 = 7;
pub const STRUCTURE_TYPE_APPLICATION_INFO: u32 = 0;
pub const STRUCTURE_TYPE_INSTANCE_CREATE_INFO: u32 = 1;
pub const STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO: u32 = 2;
pub const STRUCTURE_TYPE_DEVICE_CREATE_INFO: u32 = 3;
pub const STRUCTURE_TYPE_SUBMIT_INFO: u32 = 4;
pub const STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO: u32 = 5;
pub const STRUCTURE_TYPE_MAPPED_MEMORY_RANGE: u32 = 6;
pub const STRUCTURE_TYPE_BIND_SPARSE_INFO: u32 = 7;
pub const STRUCTURE_TYPE_FENCE_CREATE_INFO: u32 = 8;
pub const STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO: u32 = 9;
pub const STRUCTURE_TYPE_EVENT_CREATE_INFO: u32 = 10;
pub const STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO: u32 = 11;
pub const STRUCTURE_TYPE_BUFFER_CREATE_INFO: u32 = 12;
pub const STRUCTURE_TYPE_BUFFER_VIEW_CREATE_INFO: u32 = 13;
pub const STRUCTURE_TYPE_IMAGE_CREATE_INFO: u32 = 14;
pub const STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO: u32 = 15;
pub const STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO: u32 = 16;
pub const STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO: u32 = 17;
pub const STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO: u32 = 18;
pub const STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO: u32 = 19;
pub const STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO: u32 = 20;
pub const STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO: u32 = 21;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO: u32 = 22;
pub const STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO: u32 = 23;
pub const STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO: u32 = 24;
pub const STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO: u32 = 25;
pub const STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO: u32 = 26;
pub const STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO: u32 = 27;
pub const STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO: u32 = 28;
pub const STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO: u32 = 29;
pub const STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO: u32 = 30;
pub const STRUCTURE_TYPE_SAMPLER_CREATE_INFO: u32 = 31;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO: u32 = 32;
pub const STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO: u32 = 33;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO: u32 = 34;
pub const STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET: u32 = 35;
pub const STRUCTURE_TYPE_COPY_DESCRIPTOR_SET: u32 = 36;
pub const STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO: u32 = 37;
pub const STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO: u32 = 38;
pub const STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO: u32 = 39;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO: u32 = 40;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO: u32 = 41;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO: u32 = 42;
pub const STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO: u32 = 43;
pub const STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER: u32 = 44;
pub const STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER: u32 = 45;
pub const STRUCTURE_TYPE_MEMORY_BARRIER: u32 = 46;
pub const STRUCTURE_TYPE_LOADER_INSTANCE_CREATE_INFO: u32 = 47;
pub const STRUCTURE_TYPE_LOADER_DEVICE_CREATE_INFO: u32 = 48;
pub const STRUCTURE_TYPE_BIND_BUFFER_MEMORY_INFO: u32 = 1000157000;
pub const STRUCTURE_TYPE_BIND_IMAGE_MEMORY_INFO: u32 = 1000157001;
pub const STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS: u32 = 1000127000;
pub const STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO: u32 = 1000127001;
pub const STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO: u32 = 1000060000;
pub const STRUCTURE_TYPE_DEVICE_GROUP_COMMAND_BUFFER_BEGIN_INFO: u32 = 1000060004;
pub const STRUCTURE_TYPE_DEVICE_GROUP_SUBMIT_INFO: u32 = 1000060005;
pub const STRUCTURE_TYPE_DEVICE_GROUP_BIND_SPARSE_INFO: u32 = 1000060006;
pub const STRUCTURE_TYPE_BIND_BUFFER_MEMORY_DEVICE_GROUP_INFO: u32 = 1000060013;
pub const STRUCTURE_TYPE_BIND_IMAGE_MEMORY_DEVICE_GROUP_INFO: u32 = 1000060014;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_GROUP_PROPERTIES: u32 = 1000070000;
pub const STRUCTURE_TYPE_DEVICE_GROUP_DEVICE_CREATE_INFO: u32 = 1000070001;
pub const STRUCTURE_TYPE_BUFFER_MEMORY_REQUIREMENTS_INFO_2: u32 = 1000146000;
pub const STRUCTURE_TYPE_IMAGE_MEMORY_REQUIREMENTS_INFO_2: u32 = 1000146001;
pub const STRUCTURE_TYPE_IMAGE_SPARSE_MEMORY_REQUIREMENTS_INFO_2: u32 = 1000146002;
pub const STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2: u32 = 1000146003;
pub const STRUCTURE_TYPE_SPARSE_IMAGE_MEMORY_REQUIREMENTS_2: u32 = 1000146004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2: u32 = 1000059000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2: u32 = 1000059001;
pub const STRUCTURE_TYPE_FORMAT_PROPERTIES_2: u32 = 1000059002;
pub const STRUCTURE_TYPE_IMAGE_FORMAT_PROPERTIES_2: u32 = 1000059003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_FORMAT_INFO_2: u32 = 1000059004;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_PROPERTIES_2: u32 = 1000059005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2: u32 = 1000059006;
pub const STRUCTURE_TYPE_SPARSE_IMAGE_FORMAT_PROPERTIES_2: u32 = 1000059007;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SPARSE_IMAGE_FORMAT_INFO_2: u32 = 1000059008;
pub const STRUCTURE_TYPE_IMAGE_VIEW_USAGE_CREATE_INFO: u32 = 1000117002;
pub const STRUCTURE_TYPE_PROTECTED_SUBMIT_INFO: u32 = 1000145000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_FEATURES: u32 = 1000145001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_PROPERTIES: u32 = 1000145002;
pub const STRUCTURE_TYPE_DEVICE_QUEUE_INFO_2: u32 = 1000145003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_IMAGE_FORMAT_INFO: u32 = 1000071000;
pub const STRUCTURE_TYPE_EXTERNAL_IMAGE_FORMAT_PROPERTIES: u32 = 1000071001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_BUFFER_INFO: u32 = 1000071002;
pub const STRUCTURE_TYPE_EXTERNAL_BUFFER_PROPERTIES: u32 = 1000071003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES: u32 = 1000071004;
pub const STRUCTURE_TYPE_EXTERNAL_MEMORY_BUFFER_CREATE_INFO: u32 = 1000072000;
pub const STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO: u32 = 1000072001;
pub const STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO: u32 = 1000072002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FENCE_INFO: u32 = 1000112000;
pub const STRUCTURE_TYPE_EXTERNAL_FENCE_PROPERTIES: u32 = 1000112001;
pub const STRUCTURE_TYPE_EXPORT_FENCE_CREATE_INFO: u32 = 1000113000;
pub const STRUCTURE_TYPE_EXPORT_SEMAPHORE_CREATE_INFO: u32 = 1000077000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_SEMAPHORE_INFO: u32 = 1000076000;
pub const STRUCTURE_TYPE_EXTERNAL_SEMAPHORE_PROPERTIES: u32 = 1000076001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_PROPERTIES: u32 = 1000094000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_16BIT_STORAGE_FEATURES: u32 = 1000083000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VARIABLE_POINTERS_FEATURES: u32 = 1000120000;
pub const STRUCTURE_TYPE_DESCRIPTOR_UPDATE_TEMPLATE_CREATE_INFO: u32 = 1000085000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_3_PROPERTIES: u32 = 1000168000;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_SUPPORT: u32 = 1000168001;
pub const STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_CREATE_INFO: u32 = 1000156000;
pub const STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_INFO: u32 = 1000156001;
pub const STRUCTURE_TYPE_BIND_IMAGE_PLANE_MEMORY_INFO: u32 = 1000156002;
pub const STRUCTURE_TYPE_IMAGE_PLANE_MEMORY_REQUIREMENTS_INFO: u32 = 1000156003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_YCBCR_CONVERSION_FEATURES: u32 = 1000156004;
pub const STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_IMAGE_FORMAT_PROPERTIES: u32 = 1000156005;
pub const STRUCTURE_TYPE_DEVICE_GROUP_RENDER_PASS_BEGIN_INFO: u32 = 1000060003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_POINT_CLIPPING_PROPERTIES: u32 = 1000117000;
pub const STRUCTURE_TYPE_RENDER_PASS_INPUT_ATTACHMENT_ASPECT_CREATE_INFO: u32 = 1000117001;
pub const STRUCTURE_TYPE_PIPELINE_TESSELLATION_DOMAIN_ORIGIN_STATE_CREATE_INFO: u32 = 1000117003;
pub const STRUCTURE_TYPE_RENDER_PASS_MULTIVIEW_CREATE_INFO: u32 = 1000053000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_FEATURES: u32 = 1000053001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PROPERTIES: u32 = 1000053002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DRAW_PARAMETERS_FEATURES: u32 = 1000063000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES: u32 = 1000196000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES: u32 = 49;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES: u32 = 50;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES: u32 = 51;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES: u32 = 52;
pub const STRUCTURE_TYPE_IMAGE_FORMAT_LIST_CREATE_INFO: u32 = 1000147000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_MEMORY_MODEL_FEATURES: u32 = 1000211000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_QUERY_RESET_FEATURES: u32 = 1000261000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES: u32 = 1000207000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_PROPERTIES: u32 = 1000207001;
pub const STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO: u32 = 1000207002;
pub const STRUCTURE_TYPE_TIMELINE_SEMAPHORE_SUBMIT_INFO: u32 = 1000207003;
pub const STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO: u32 = 1000207004;
pub const STRUCTURE_TYPE_SEMAPHORE_SIGNAL_INFO: u32 = 1000207005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES: u32 = 1000257000;
pub const STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO: u32 = 1000244001;
pub const STRUCTURE_TYPE_BUFFER_OPAQUE_CAPTURE_ADDRESS_CREATE_INFO: u32 = 1000257002;
pub const STRUCTURE_TYPE_MEMORY_OPAQUE_CAPTURE_ADDRESS_ALLOCATE_INFO: u32 = 1000257003;
pub const STRUCTURE_TYPE_DEVICE_MEMORY_OPAQUE_CAPTURE_ADDRESS_INFO: u32 = 1000257004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_8BIT_STORAGE_FEATURES: u32 = 1000177000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_INT64_FEATURES: u32 = 1000180000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT16_INT8_FEATURES: u32 = 1000082000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FLOAT_CONTROLS_PROPERTIES: u32 = 1000197000;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO: u32 = 1000161000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_FEATURES: u32 = 1000161001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_PROPERTIES: u32 = 1000161002;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_ALLOCATE_INFO: u32 = 1000161003;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_LAYOUT_SUPPORT: u32 = 1000161004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SCALAR_BLOCK_LAYOUT_FEATURES: u32 = 1000221000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_FILTER_MINMAX_PROPERTIES: u32 = 1000130000;
pub const STRUCTURE_TYPE_SAMPLER_REDUCTION_MODE_CREATE_INFO: u32 = 1000130001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFORM_BUFFER_STANDARD_LAYOUT_FEATURES: u32 = 1000253000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_EXTENDED_TYPES_FEATURES: u32 = 1000175000;
pub const STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2: u32 = 1000109000;
pub const STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2: u32 = 1000109001;
pub const STRUCTURE_TYPE_SUBPASS_DESCRIPTION_2: u32 = 1000109002;
pub const STRUCTURE_TYPE_SUBPASS_DEPENDENCY_2: u32 = 1000109003;
pub const STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO_2: u32 = 1000109004;
pub const STRUCTURE_TYPE_SUBPASS_BEGIN_INFO: u32 = 1000109005;
pub const STRUCTURE_TYPE_SUBPASS_END_INFO: u32 = 1000109006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES: u32 = 1000199000;
pub const STRUCTURE_TYPE_SUBPASS_DESCRIPTION_DEPTH_STENCIL_RESOLVE: u32 = 1000199001;
pub const STRUCTURE_TYPE_IMAGE_STENCIL_USAGE_CREATE_INFO: u32 = 1000246000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGELESS_FRAMEBUFFER_FEATURES: u32 = 1000108000;
pub const STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENTS_CREATE_INFO: u32 = 1000108001;
pub const STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENT_IMAGE_INFO: u32 = 1000108002;
pub const STRUCTURE_TYPE_RENDER_PASS_ATTACHMENT_BEGIN_INFO: u32 = 1000108003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SEPARATE_DEPTH_STENCIL_LAYOUTS_FEATURES: u32 = 1000241000;
pub const STRUCTURE_TYPE_ATTACHMENT_REFERENCE_STENCIL_LAYOUT: u32 = 1000241001;
pub const STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_STENCIL_LAYOUT: u32 = 1000241002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES: u32 = 53;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_PROPERTIES: u32 = 54;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TOOL_PROPERTIES: u32 = 1000245000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIVATE_DATA_FEATURES: u32 = 1000295000;
pub const STRUCTURE_TYPE_DEVICE_PRIVATE_DATA_CREATE_INFO: u32 = 1000295001;
pub const STRUCTURE_TYPE_PRIVATE_DATA_SLOT_CREATE_INFO: u32 = 1000295002;
pub const STRUCTURE_TYPE_MEMORY_BARRIER_2: u32 = 1000314000;
pub const STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER_2: u32 = 1000314001;
pub const STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2: u32 = 1000314002;
pub const STRUCTURE_TYPE_DEPENDENCY_INFO: u32 = 1000314003;
pub const STRUCTURE_TYPE_SUBMIT_INFO_2: u32 = 1000314004;
pub const STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO: u32 = 1000314005;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO: u32 = 1000314006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES: u32 = 1000314007;
pub const STRUCTURE_TYPE_COPY_BUFFER_INFO_2: u32 = 1000337000;
pub const STRUCTURE_TYPE_COPY_IMAGE_INFO_2: u32 = 1000337001;
pub const STRUCTURE_TYPE_COPY_BUFFER_TO_IMAGE_INFO_2: u32 = 1000337002;
pub const STRUCTURE_TYPE_COPY_IMAGE_TO_BUFFER_INFO_2: u32 = 1000337003;
pub const STRUCTURE_TYPE_BUFFER_COPY_2: u32 = 1000337006;
pub const STRUCTURE_TYPE_IMAGE_COPY_2: u32 = 1000337007;
pub const STRUCTURE_TYPE_BUFFER_IMAGE_COPY_2: u32 = 1000337009;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_HDR_FEATURES: u32 = 1000066000;
pub const STRUCTURE_TYPE_FORMAT_PROPERTIES_3: u32 = 1000360000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_FEATURES: u32 = 1000413000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_PROPERTIES: u32 = 1000413001;
pub const STRUCTURE_TYPE_DEVICE_BUFFER_MEMORY_REQUIREMENTS: u32 = 1000413002;
pub const STRUCTURE_TYPE_DEVICE_IMAGE_MEMORY_REQUIREMENTS: u32 = 1000413003;
pub const STRUCTURE_TYPE_PIPELINE_CREATION_FEEDBACK_CREATE_INFO: u32 = 1000192000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TERMINATE_INVOCATION_FEATURES: u32 = 1000215000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DEMOTE_TO_HELPER_INVOCATION_FEATURES: u32 = 1000276000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CREATION_CACHE_CONTROL_FEATURES: u32 = 1000297000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_WORKGROUP_MEMORY_FEATURES: u32 = 1000325000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ROBUSTNESS_FEATURES: u32 = 1000335000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_PROPERTIES: u32 = 1000225000;
pub const STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO: u32 = 1000225001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_FEATURES: u32 = 1000225002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_FEATURES: u32 = 1000138000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_PROPERTIES: u32 = 1000138001;
pub const STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_INLINE_UNIFORM_BLOCK: u32 = 1000138002;
pub const STRUCTURE_TYPE_DESCRIPTOR_POOL_INLINE_UNIFORM_BLOCK_CREATE_INFO: u32 = 1000138003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_FEATURES: u32 = 1000280000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_PROPERTIES: u32 = 1000280001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_PROPERTIES: u32 = 1000281001;
pub const STRUCTURE_TYPE_BLIT_IMAGE_INFO_2: u32 = 1000337004;
pub const STRUCTURE_TYPE_RESOLVE_IMAGE_INFO_2: u32 = 1000337005;
pub const STRUCTURE_TYPE_IMAGE_BLIT_2: u32 = 1000337008;
pub const STRUCTURE_TYPE_IMAGE_RESOLVE_2: u32 = 1000337010;
pub const STRUCTURE_TYPE_RENDERING_INFO: u32 = 1000044000;
pub const STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO: u32 = 1000044001;
pub const STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO: u32 = 1000044002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES: u32 = 1000044003;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDERING_INFO: u32 = 1000044004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_FEATURES: u32 = 55;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_PROPERTIES: u32 = 56;
pub const STRUCTURE_TYPE_DEVICE_QUEUE_GLOBAL_PRIORITY_CREATE_INFO: u32 = 1000174000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_GLOBAL_PRIORITY_QUERY_FEATURES: u32 = 1000388000;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_GLOBAL_PRIORITY_PROPERTIES: u32 = 1000388001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_INDEX_TYPE_UINT8_FEATURES: u32 = 1000265000;
pub const STRUCTURE_TYPE_MEMORY_MAP_INFO: u32 = 1000271000;
pub const STRUCTURE_TYPE_MEMORY_UNMAP_INFO: u32 = 1000271001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_FEATURES: u32 = 1000470000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_PROPERTIES: u32 = 1000470001;
pub const STRUCTURE_TYPE_DEVICE_IMAGE_SUBRESOURCE_INFO: u32 = 1000470004;
pub const STRUCTURE_TYPE_SUBRESOURCE_LAYOUT_2: u32 = 1000338002;
pub const STRUCTURE_TYPE_IMAGE_SUBRESOURCE_2: u32 = 1000338003;
pub const STRUCTURE_TYPE_BUFFER_USAGE_FLAGS_2_CREATE_INFO: u32 = 1000470006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_FEATURES: u32 = 1000545000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_PROPERTIES: u32 = 1000545001;
pub const STRUCTURE_TYPE_BIND_MEMORY_STATUS: u32 = 1000545002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_FEATURES: u32 = 1000270000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_PROPERTIES: u32 = 1000270001;
pub const STRUCTURE_TYPE_MEMORY_TO_IMAGE_COPY: u32 = 1000270002;
pub const STRUCTURE_TYPE_IMAGE_TO_MEMORY_COPY: u32 = 1000270003;
pub const STRUCTURE_TYPE_COPY_IMAGE_TO_MEMORY_INFO: u32 = 1000270004;
pub const STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INFO: u32 = 1000270005;
pub const STRUCTURE_TYPE_HOST_IMAGE_LAYOUT_TRANSITION_INFO: u32 = 1000270006;
pub const STRUCTURE_TYPE_COPY_IMAGE_TO_IMAGE_INFO: u32 = 1000270007;
pub const STRUCTURE_TYPE_SUBRESOURCE_HOST_MEMCPY_SIZE: u32 = 1000270008;
pub const STRUCTURE_TYPE_HOST_IMAGE_COPY_DEVICE_PERFORMANCE_QUERY: u32 = 1000270009;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_ROTATE_FEATURES: u32 = 1000416000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT_CONTROLS_2_FEATURES: u32 = 1000528000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EXPECT_ASSUME_FEATURES: u32 = 1000544000;
pub const STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO: u32 = 1000470005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES: u32 = 1000080000;
pub const STRUCTURE_TYPE_BIND_DESCRIPTOR_SETS_INFO: u32 = 1000545003;
pub const STRUCTURE_TYPE_PUSH_CONSTANTS_INFO: u32 = 1000545004;
pub const STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_INFO: u32 = 1000545005;
pub const STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_WITH_TEMPLATE_INFO: u32 = 1000545006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROTECTED_ACCESS_FEATURES: u32 = 1000466000;
pub const STRUCTURE_TYPE_PIPELINE_ROBUSTNESS_CREATE_INFO: u32 = 1000068000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_FEATURES: u32 = 1000068001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_PROPERTIES: u32 = 1000068002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_FEATURES: u32 = 1000259000;
pub const STRUCTURE_TYPE_PIPELINE_RASTERIZATION_LINE_STATE_CREATE_INFO: u32 = 1000259001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_PROPERTIES: u32 = 1000259002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES: u32 = 1000525000;
pub const STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_DIVISOR_STATE_CREATE_INFO: u32 = 1000190001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_FEATURES: u32 = 1000190002;
pub const STRUCTURE_TYPE_RENDERING_AREA_INFO: u32 = 1000470003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_LOCAL_READ_FEATURES: u32 = 1000232000;
pub const STRUCTURE_TYPE_RENDERING_ATTACHMENT_LOCATION_INFO: u32 = 1000232001;
pub const STRUCTURE_TYPE_RENDERING_INPUT_ATTACHMENT_INDEX_INFO: u32 = 1000232002;
pub const STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: u32 = 1000001000;
pub const STRUCTURE_TYPE_PRESENT_INFO_KHR: u32 = 1000001001;
pub const STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_CAPABILITIES_KHR: u32 = 1000060007;
pub const STRUCTURE_TYPE_IMAGE_SWAPCHAIN_CREATE_INFO_KHR: u32 = 1000060008;
pub const STRUCTURE_TYPE_BIND_IMAGE_MEMORY_SWAPCHAIN_INFO_KHR: u32 = 1000060009;
pub const STRUCTURE_TYPE_ACQUIRE_NEXT_IMAGE_INFO_KHR: u32 = 1000060010;
pub const STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_INFO_KHR: u32 = 1000060011;
pub const STRUCTURE_TYPE_DEVICE_GROUP_SWAPCHAIN_CREATE_INFO_KHR: u32 = 1000060012;
pub const STRUCTURE_TYPE_DISPLAY_MODE_CREATE_INFO_KHR: u32 = 1000002000;
pub const STRUCTURE_TYPE_DISPLAY_SURFACE_CREATE_INFO_KHR: u32 = 1000002001;
pub const STRUCTURE_TYPE_DISPLAY_PRESENT_INFO_KHR: u32 = 1000003000;
pub const STRUCTURE_TYPE_XLIB_SURFACE_CREATE_INFO_KHR: u32 = 1000004000;
pub const STRUCTURE_TYPE_XCB_SURFACE_CREATE_INFO_KHR: u32 = 1000005000;
pub const STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR: u32 = 1000006000;
pub const STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR: u32 = 1000008000;
pub const STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR: u32 = 1000009000;
pub const STRUCTURE_TYPE_DEBUG_REPORT_CALLBACK_CREATE_INFO_EXT: u32 = 1000011000;
pub const STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_RASTERIZATION_ORDER_AMD: u32 = 1000018000;
pub const STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_NAME_INFO_EXT: u32 = 1000022000;
pub const STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_TAG_INFO_EXT: u32 = 1000022001;
pub const STRUCTURE_TYPE_DEBUG_MARKER_MARKER_INFO_EXT: u32 = 1000022002;
pub const STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR: u32 = 1000023000;
pub const STRUCTURE_TYPE_VIDEO_CAPABILITIES_KHR: u32 = 1000023001;
pub const STRUCTURE_TYPE_VIDEO_PICTURE_RESOURCE_INFO_KHR: u32 = 1000023002;
pub const STRUCTURE_TYPE_VIDEO_SESSION_MEMORY_REQUIREMENTS_KHR: u32 = 1000023003;
pub const STRUCTURE_TYPE_BIND_VIDEO_SESSION_MEMORY_INFO_KHR: u32 = 1000023004;
pub const STRUCTURE_TYPE_VIDEO_SESSION_CREATE_INFO_KHR: u32 = 1000023005;
pub const STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000023006;
pub const STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_UPDATE_INFO_KHR: u32 = 1000023007;
pub const STRUCTURE_TYPE_VIDEO_BEGIN_CODING_INFO_KHR: u32 = 1000023008;
pub const STRUCTURE_TYPE_VIDEO_END_CODING_INFO_KHR: u32 = 1000023009;
pub const STRUCTURE_TYPE_VIDEO_CODING_CONTROL_INFO_KHR: u32 = 1000023010;
pub const STRUCTURE_TYPE_VIDEO_REFERENCE_SLOT_INFO_KHR: u32 = 1000023011;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_VIDEO_PROPERTIES_KHR: u32 = 1000023012;
pub const STRUCTURE_TYPE_VIDEO_PROFILE_LIST_INFO_KHR: u32 = 1000023013;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_FORMAT_INFO_KHR: u32 = 1000023014;
pub const STRUCTURE_TYPE_VIDEO_FORMAT_PROPERTIES_KHR: u32 = 1000023015;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_QUERY_RESULT_STATUS_PROPERTIES_KHR: u32 = 1000023016;
pub const STRUCTURE_TYPE_VIDEO_DECODE_INFO_KHR: u32 = 1000024000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_CAPABILITIES_KHR: u32 = 1000024001;
pub const STRUCTURE_TYPE_VIDEO_DECODE_USAGE_INFO_KHR: u32 = 1000024002;
pub const STRUCTURE_TYPE_DEDICATED_ALLOCATION_IMAGE_CREATE_INFO_NV: u32 = 1000026000;
pub const STRUCTURE_TYPE_DEDICATED_ALLOCATION_BUFFER_CREATE_INFO_NV: u32 = 1000026001;
pub const STRUCTURE_TYPE_DEDICATED_ALLOCATION_MEMORY_ALLOCATE_INFO_NV: u32 = 1000026002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_FEATURES_EXT: u32 = 1000028000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_PROPERTIES_EXT: u32 = 1000028001;
pub const STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_STREAM_CREATE_INFO_EXT: u32 = 1000028002;
pub const STRUCTURE_TYPE_CU_MODULE_CREATE_INFO_NVX: u32 = 1000029000;
pub const STRUCTURE_TYPE_CU_FUNCTION_CREATE_INFO_NVX: u32 = 1000029001;
pub const STRUCTURE_TYPE_CU_LAUNCH_INFO_NVX: u32 = 1000029002;
pub const STRUCTURE_TYPE_CU_MODULE_TEXTURING_MODE_CREATE_INFO_NVX: u32 = 1000029004;
pub const STRUCTURE_TYPE_IMAGE_VIEW_HANDLE_INFO_NVX: u32 = 1000030000;
pub const STRUCTURE_TYPE_IMAGE_VIEW_ADDRESS_PROPERTIES_NVX: u32 = 1000030001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_CAPABILITIES_KHR: u32 = 1000038000;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000038001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR: u32 = 1000038002;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_PICTURE_INFO_KHR: u32 = 1000038003;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_DPB_SLOT_INFO_KHR: u32 = 1000038004;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_NALU_SLICE_INFO_KHR: u32 = 1000038005;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_GOP_REMAINING_FRAME_INFO_KHR: u32 = 1000038006;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_PROFILE_INFO_KHR: u32 = 1000038007;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_INFO_KHR: u32 = 1000038008;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_LAYER_INFO_KHR: u32 = 1000038009;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_CREATE_INFO_KHR: u32 = 1000038010;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUALITY_LEVEL_PROPERTIES_KHR: u32 = 1000038011;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_GET_INFO_KHR: u32 = 1000038012;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_FEEDBACK_INFO_KHR: u32 = 1000038013;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_CAPABILITIES_KHR: u32 = 1000039000;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000039001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR: u32 = 1000039002;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_PICTURE_INFO_KHR: u32 = 1000039003;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_DPB_SLOT_INFO_KHR: u32 = 1000039004;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_NALU_SLICE_SEGMENT_INFO_KHR: u32 = 1000039005;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_GOP_REMAINING_FRAME_INFO_KHR: u32 = 1000039006;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_PROFILE_INFO_KHR: u32 = 1000039007;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_INFO_KHR: u32 = 1000039009;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_LAYER_INFO_KHR: u32 = 1000039010;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_CREATE_INFO_KHR: u32 = 1000039011;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUALITY_LEVEL_PROPERTIES_KHR: u32 = 1000039012;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_GET_INFO_KHR: u32 = 1000039013;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_FEEDBACK_INFO_KHR: u32 = 1000039014;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H264_CAPABILITIES_KHR: u32 = 1000040000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H264_PICTURE_INFO_KHR: u32 = 1000040001;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H264_PROFILE_INFO_KHR: u32 = 1000040003;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000040004;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR: u32 = 1000040005;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H264_DPB_SLOT_INFO_KHR: u32 = 1000040006;
pub const STRUCTURE_TYPE_TEXTURE_LOD_GATHER_FORMAT_PROPERTIES_AMD: u32 = 1000041000;
pub const STRUCTURE_TYPE_STREAM_DESCRIPTOR_SURFACE_CREATE_INFO_GGP: u32 = 1000049000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CORNER_SAMPLED_IMAGE_FEATURES_NV: u32 = 1000050000;
pub const STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO_NV: u32 = 1000056000;
pub const STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO_NV: u32 = 1000056001;
pub const STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_NV: u32 = 1000057000;
pub const STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_NV: u32 = 1000057001;
pub const STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_NV: u32 = 1000058000;
pub const STRUCTURE_TYPE_VALIDATION_FLAGS_EXT: u32 = 1000061000;
pub const STRUCTURE_TYPE_VI_SURFACE_CREATE_INFO_NN: u32 = 1000062000;
pub const STRUCTURE_TYPE_IMAGE_VIEW_ASTC_DECODE_MODE_EXT: u32 = 1000067000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ASTC_DECODE_FEATURES_EXT: u32 = 1000067001;
pub const STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_KHR: u32 = 1000073000;
pub const STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_KHR: u32 = 1000073001;
pub const STRUCTURE_TYPE_MEMORY_WIN32_HANDLE_PROPERTIES_KHR: u32 = 1000073002;
pub const STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR: u32 = 1000073003;
pub const STRUCTURE_TYPE_IMPORT_MEMORY_FD_INFO_KHR: u32 = 1000074000;
pub const STRUCTURE_TYPE_MEMORY_FD_PROPERTIES_KHR: u32 = 1000074001;
pub const STRUCTURE_TYPE_MEMORY_GET_FD_INFO_KHR: u32 = 1000074002;
pub const STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_KHR: u32 = 1000075000;
pub const STRUCTURE_TYPE_IMPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR: u32 = 1000078000;
pub const STRUCTURE_TYPE_EXPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR: u32 = 1000078001;
pub const STRUCTURE_TYPE_D3D12_FENCE_SUBMIT_INFO_KHR: u32 = 1000078002;
pub const STRUCTURE_TYPE_SEMAPHORE_GET_WIN32_HANDLE_INFO_KHR: u32 = 1000078003;
pub const STRUCTURE_TYPE_IMPORT_SEMAPHORE_FD_INFO_KHR: u32 = 1000079000;
pub const STRUCTURE_TYPE_SEMAPHORE_GET_FD_INFO_KHR: u32 = 1000079001;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_CONDITIONAL_RENDERING_INFO_EXT: u32 = 1000081000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CONDITIONAL_RENDERING_FEATURES_EXT: u32 = 1000081001;
pub const STRUCTURE_TYPE_CONDITIONAL_RENDERING_BEGIN_INFO_EXT: u32 = 1000081002;
pub const STRUCTURE_TYPE_PRESENT_REGIONS_KHR: u32 = 1000084000;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_W_SCALING_STATE_CREATE_INFO_NV: u32 = 1000087000;
pub const STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_EXT: u32 = 1000090000;
pub const STRUCTURE_TYPE_DISPLAY_POWER_INFO_EXT: u32 = 1000091000;
pub const STRUCTURE_TYPE_DEVICE_EVENT_INFO_EXT: u32 = 1000091001;
pub const STRUCTURE_TYPE_DISPLAY_EVENT_INFO_EXT: u32 = 1000091002;
pub const STRUCTURE_TYPE_SWAPCHAIN_COUNTER_CREATE_INFO_EXT: u32 = 1000091003;
pub const STRUCTURE_TYPE_PRESENT_TIMES_INFO_GOOGLE: u32 = 1000092000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_ATTRIBUTES_PROPERTIES_NVX: u32 = 1000097000;
pub const STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_ATTRIBUTES_INFO_NVX: u32 = 1000044009;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_SWIZZLE_STATE_CREATE_INFO_NV: u32 = 1000098000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DISCARD_RECTANGLE_PROPERTIES_EXT: u32 = 1000099000;
pub const STRUCTURE_TYPE_PIPELINE_DISCARD_RECTANGLE_STATE_CREATE_INFO_EXT: u32 = 1000099001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CONSERVATIVE_RASTERIZATION_PROPERTIES_EXT: u32 = 1000101000;
pub const STRUCTURE_TYPE_PIPELINE_RASTERIZATION_CONSERVATIVE_STATE_CREATE_INFO_EXT: u32 = 1000101001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_ENABLE_FEATURES_EXT: u32 = 1000102000;
pub const STRUCTURE_TYPE_PIPELINE_RASTERIZATION_DEPTH_CLIP_STATE_CREATE_INFO_EXT: u32 = 1000102001;
pub const STRUCTURE_TYPE_HDR_METADATA_EXT: u32 = 1000105000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RELAXED_LINE_RASTERIZATION_FEATURES_IMG: u32 = 1000110000;
pub const STRUCTURE_TYPE_SHARED_PRESENT_SURFACE_CAPABILITIES_KHR: u32 = 1000111000;
pub const STRUCTURE_TYPE_IMPORT_FENCE_WIN32_HANDLE_INFO_KHR: u32 = 1000114000;
pub const STRUCTURE_TYPE_EXPORT_FENCE_WIN32_HANDLE_INFO_KHR: u32 = 1000114001;
pub const STRUCTURE_TYPE_FENCE_GET_WIN32_HANDLE_INFO_KHR: u32 = 1000114002;
pub const STRUCTURE_TYPE_IMPORT_FENCE_FD_INFO_KHR: u32 = 1000115000;
pub const STRUCTURE_TYPE_FENCE_GET_FD_INFO_KHR: u32 = 1000115001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_FEATURES_KHR: u32 = 1000116000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_PROPERTIES_KHR: u32 = 1000116001;
pub const STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_CREATE_INFO_KHR: u32 = 1000116002;
pub const STRUCTURE_TYPE_PERFORMANCE_QUERY_SUBMIT_INFO_KHR: u32 = 1000116003;
pub const STRUCTURE_TYPE_ACQUIRE_PROFILING_LOCK_INFO_KHR: u32 = 1000116004;
pub const STRUCTURE_TYPE_PERFORMANCE_COUNTER_KHR: u32 = 1000116005;
pub const STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_KHR: u32 = 1000116006;
pub const STRUCTURE_TYPE_PERFORMANCE_QUERY_RESERVATION_INFO_KHR: u32 = 1000116007;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SURFACE_INFO_2_KHR: u32 = 1000119000;
pub const STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_KHR: u32 = 1000119001;
pub const STRUCTURE_TYPE_SURFACE_FORMAT_2_KHR: u32 = 1000119002;
pub const STRUCTURE_TYPE_DISPLAY_PROPERTIES_2_KHR: u32 = 1000121000;
pub const STRUCTURE_TYPE_DISPLAY_PLANE_PROPERTIES_2_KHR: u32 = 1000121001;
pub const STRUCTURE_TYPE_DISPLAY_MODE_PROPERTIES_2_KHR: u32 = 1000121002;
pub const STRUCTURE_TYPE_DISPLAY_PLANE_INFO_2_KHR: u32 = 1000121003;
pub const STRUCTURE_TYPE_DISPLAY_PLANE_CAPABILITIES_2_KHR: u32 = 1000121004;
pub const STRUCTURE_TYPE_IOS_SURFACE_CREATE_INFO_MVK: u32 = 1000122000;
pub const STRUCTURE_TYPE_MACOS_SURFACE_CREATE_INFO_MVK: u32 = 1000123000;
pub const STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT: u32 = 1000128000;
pub const STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_TAG_INFO_EXT: u32 = 1000128001;
pub const STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT: u32 = 1000128002;
pub const STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT: u32 = 1000128003;
pub const STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT: u32 = 1000128004;
pub const STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_USAGE_ANDROID: u32 = 1000129000;
pub const STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID: u32 = 1000129001;
pub const STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID: u32 = 1000129002;
pub const STRUCTURE_TYPE_IMPORT_ANDROID_HARDWARE_BUFFER_INFO_ANDROID: u32 = 1000129003;
pub const STRUCTURE_TYPE_MEMORY_GET_ANDROID_HARDWARE_BUFFER_INFO_ANDROID: u32 = 1000129004;
pub const STRUCTURE_TYPE_EXTERNAL_FORMAT_ANDROID: u32 = 1000129005;
pub const STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_2_ANDROID: u32 = 1000129006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_GPA_FEATURES_AMD: u32 = 1000133000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_GPA_PROPERTIES_AMD: u32 = 1000133001;
pub const STRUCTURE_TYPE_GPA_SAMPLE_BEGIN_INFO_AMD: u32 = 1000133002;
pub const STRUCTURE_TYPE_GPA_SESSION_CREATE_INFO_AMD: u32 = 1000133003;
pub const STRUCTURE_TYPE_GPA_DEVICE_CLOCK_MODE_INFO_AMD: u32 = 1000133004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_GPA_PROPERTIES_2_AMD: u32 = 1000133005;
pub const STRUCTURE_TYPE_GPA_DEVICE_GET_CLOCK_INFO_AMD: u32 = 1000133006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_FEATURES_AMDX: u32 = 1000134000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_PROPERTIES_AMDX: u32 = 1000134001;
pub const STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_SCRATCH_SIZE_AMDX: u32 = 1000134002;
pub const STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_CREATE_INFO_AMDX: u32 = 1000134003;
pub const STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_NODE_CREATE_INFO_AMDX: u32 = 1000134004;
pub const STRUCTURE_TYPE_TEXEL_BUFFER_DESCRIPTOR_INFO_EXT: u32 = 1000135000;
pub const STRUCTURE_TYPE_IMAGE_DESCRIPTOR_INFO_EXT: u32 = 1000135001;
pub const STRUCTURE_TYPE_RESOURCE_DESCRIPTOR_INFO_EXT: u32 = 1000135002;
pub const STRUCTURE_TYPE_BIND_HEAP_INFO_EXT: u32 = 1000135003;
pub const STRUCTURE_TYPE_PUSH_DATA_INFO_EXT: u32 = 1000135004;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT: u32 = 1000135005;
pub const STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT: u32 = 1000135006;
pub const STRUCTURE_TYPE_OPAQUE_CAPTURE_DATA_CREATE_INFO_EXT: u32 = 1000135007;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_PROPERTIES_EXT: u32 = 1000135008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_FEATURES_EXT: u32 = 1000135009;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_DESCRIPTOR_HEAP_INFO_EXT: u32 = 1000135010;
pub const STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_INDEX_CREATE_INFO_EXT: u32 = 1000135011;
pub const STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_PUSH_DATA_TOKEN_NV: u32 = 1000135012;
pub const STRUCTURE_TYPE_SUBSAMPLED_IMAGE_FORMAT_PROPERTIES_EXT: u32 = 1000135013;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_TENSOR_PROPERTIES_ARM: u32 = 1000135014;
pub const STRUCTURE_TYPE_ATTACHMENT_SAMPLE_COUNT_INFO_AMD: u32 = 1000044008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_BFLOAT16_FEATURES_KHR: u32 = 1000141000;
pub const STRUCTURE_TYPE_SAMPLE_LOCATIONS_INFO_EXT: u32 = 1000143000;
pub const STRUCTURE_TYPE_RENDER_PASS_SAMPLE_LOCATIONS_BEGIN_INFO_EXT: u32 = 1000143001;
pub const STRUCTURE_TYPE_PIPELINE_SAMPLE_LOCATIONS_STATE_CREATE_INFO_EXT: u32 = 1000143002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLE_LOCATIONS_PROPERTIES_EXT: u32 = 1000143003;
pub const STRUCTURE_TYPE_MULTISAMPLE_PROPERTIES_EXT: u32 = 1000143004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_FEATURES_EXT: u32 = 1000148000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_PROPERTIES_EXT: u32 = 1000148001;
pub const STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_ADVANCED_STATE_CREATE_INFO_EXT: u32 = 1000148002;
pub const STRUCTURE_TYPE_PIPELINE_COVERAGE_TO_COLOR_STATE_CREATE_INFO_NV: u32 = 1000149000;
pub const STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR: u32 = 1000150007;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR: u32 = 1000150000;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR: u32 = 1000150002;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_AABBS_DATA_KHR: u32 = 1000150003;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR: u32 = 1000150004;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR: u32 = 1000150005;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR: u32 = 1000150006;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_VERSION_INFO_KHR: u32 = 1000150009;
pub const STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR: u32 = 1000150010;
pub const STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_TO_MEMORY_INFO_KHR: u32 = 1000150011;
pub const STRUCTURE_TYPE_COPY_MEMORY_TO_ACCELERATION_STRUCTURE_INFO_KHR: u32 = 1000150012;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR: u32 = 1000150013;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR: u32 = 1000150014;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR: u32 = 1000150017;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR: u32 = 1000150020;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_FEATURES_KHR: u32 = 1000347000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_PROPERTIES_KHR: u32 = 1000347001;
pub const STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_KHR: u32 = 1000150015;
pub const STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_KHR: u32 = 1000150016;
pub const STRUCTURE_TYPE_RAY_TRACING_PIPELINE_INTERFACE_CREATE_INFO_KHR: u32 = 1000150018;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR: u32 = 1000348013;
pub const STRUCTURE_TYPE_PIPELINE_COVERAGE_MODULATION_STATE_CREATE_INFO_NV: u32 = 1000152000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_FEATURES_NV: u32 = 1000154000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_PROPERTIES_NV: u32 = 1000154001;
pub const STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_EXT: u32 = 1000158000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_DRM_FORMAT_MODIFIER_INFO_EXT: u32 = 1000158002;
pub const STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_LIST_CREATE_INFO_EXT: u32 = 1000158003;
pub const STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_EXPLICIT_CREATE_INFO_EXT: u32 = 1000158004;
pub const STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_PROPERTIES_EXT: u32 = 1000158005;
pub const STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_2_EXT: u32 = 1000158006;
pub const STRUCTURE_TYPE_VALIDATION_CACHE_CREATE_INFO_EXT: u32 = 1000160000;
pub const STRUCTURE_TYPE_SHADER_MODULE_VALIDATION_CACHE_CREATE_INFO_EXT: u32 = 1000160001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_FEATURES_KHR: u32 = 1000163000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_PROPERTIES_KHR: u32 = 1000163001;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_SHADING_RATE_IMAGE_STATE_CREATE_INFO_NV: u32 = 1000164000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_FEATURES_NV: u32 = 1000164001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_PROPERTIES_NV: u32 = 1000164002;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_COARSE_SAMPLE_ORDER_STATE_CREATE_INFO_NV: u32 = 1000164005;
pub const STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_NV: u32 = 1000165000;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_NV: u32 = 1000165001;
pub const STRUCTURE_TYPE_GEOMETRY_NV: u32 = 1000165003;
pub const STRUCTURE_TYPE_GEOMETRY_TRIANGLES_NV: u32 = 1000165004;
pub const STRUCTURE_TYPE_GEOMETRY_AABB_NV: u32 = 1000165005;
pub const STRUCTURE_TYPE_BIND_ACCELERATION_STRUCTURE_MEMORY_INFO_NV: u32 = 1000165006;
pub const STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_NV: u32 = 1000165007;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_INFO_NV: u32 = 1000165008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PROPERTIES_NV: u32 = 1000165009;
pub const STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_NV: u32 = 1000165011;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_INFO_NV: u32 = 1000165012;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_REPRESENTATIVE_FRAGMENT_TEST_FEATURES_NV: u32 = 1000166000;
pub const STRUCTURE_TYPE_PIPELINE_REPRESENTATIVE_FRAGMENT_TEST_STATE_CREATE_INFO_NV: u32 = 1000166001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_IMAGE_FORMAT_INFO_EXT: u32 = 1000170000;
pub const STRUCTURE_TYPE_FILTER_CUBIC_IMAGE_VIEW_IMAGE_FORMAT_PROPERTIES_EXT: u32 = 1000170001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_CONVERSION_FEATURES_QCOM: u32 = 1000172000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ELAPSED_TIMER_QUERY_FEATURES_QCOM: u32 = 1000173000;
pub const STRUCTURE_TYPE_IMPORT_MEMORY_HOST_POINTER_INFO_EXT: u32 = 1000178000;
pub const STRUCTURE_TYPE_MEMORY_HOST_POINTER_PROPERTIES_EXT: u32 = 1000178001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_HOST_PROPERTIES_EXT: u32 = 1000178002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CLOCK_FEATURES_KHR: u32 = 1000181000;
pub const STRUCTURE_TYPE_PIPELINE_COMPILER_CONTROL_CREATE_INFO_AMD: u32 = 1000183000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_AMD: u32 = 1000185000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H265_CAPABILITIES_KHR: u32 = 1000187000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000187001;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR: u32 = 1000187002;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H265_PROFILE_INFO_KHR: u32 = 1000187003;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H265_PICTURE_INFO_KHR: u32 = 1000187004;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H265_DPB_SLOT_INFO_KHR: u32 = 1000187005;
pub const STRUCTURE_TYPE_DEVICE_MEMORY_OVERALLOCATION_CREATE_INFO_AMD: u32 = 1000189000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES_EXT: u32 = 1000190000;
pub const STRUCTURE_TYPE_PRESENT_FRAME_TOKEN_GGP: u32 = 1000191000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_NV: u32 = 1000202000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_NV: u32 = 1000202001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_FOOTPRINT_FEATURES_NV: u32 = 1000204000;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_EXCLUSIVE_SCISSOR_STATE_CREATE_INFO_NV: u32 = 1000205000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXCLUSIVE_SCISSOR_FEATURES_NV: u32 = 1000205002;
pub const STRUCTURE_TYPE_CHECKPOINT_DATA_NV: u32 = 1000206000;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_NV: u32 = 1000206001;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_2_NV: u32 = 1000314008;
pub const STRUCTURE_TYPE_CHECKPOINT_DATA_2_NV: u32 = 1000314009;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_TIMING_FEATURES_EXT: u32 = 1000208000;
pub const STRUCTURE_TYPE_SWAPCHAIN_TIMING_PROPERTIES_EXT: u32 = 1000208001;
pub const STRUCTURE_TYPE_SWAPCHAIN_TIME_DOMAIN_PROPERTIES_EXT: u32 = 1000208002;
pub const STRUCTURE_TYPE_PRESENT_TIMINGS_INFO_EXT: u32 = 1000208003;
pub const STRUCTURE_TYPE_PRESENT_TIMING_INFO_EXT: u32 = 1000208004;
pub const STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_INFO_EXT: u32 = 1000208005;
pub const STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_PROPERTIES_EXT: u32 = 1000208006;
pub const STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_EXT: u32 = 1000208007;
pub const STRUCTURE_TYPE_PRESENT_TIMING_SURFACE_CAPABILITIES_EXT: u32 = 1000208008;
pub const STRUCTURE_TYPE_SWAPCHAIN_CALIBRATED_TIMESTAMP_INFO_EXT: u32 = 1000208009;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_FUNCTIONS_2_FEATURES_INTEL: u32 = 1000209000;
pub const STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_QUERY_CREATE_INFO_INTEL: u32 = 1000210000;
pub const STRUCTURE_TYPE_INITIALIZE_PERFORMANCE_API_INFO_INTEL: u32 = 1000210001;
pub const STRUCTURE_TYPE_PERFORMANCE_MARKER_INFO_INTEL: u32 = 1000210002;
pub const STRUCTURE_TYPE_PERFORMANCE_STREAM_MARKER_INFO_INTEL: u32 = 1000210003;
pub const STRUCTURE_TYPE_PERFORMANCE_OVERRIDE_INFO_INTEL: u32 = 1000210004;
pub const STRUCTURE_TYPE_PERFORMANCE_CONFIGURATION_ACQUIRE_INFO_INTEL: u32 = 1000210005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PCI_BUS_INFO_PROPERTIES_EXT: u32 = 1000212000;
pub const STRUCTURE_TYPE_DISPLAY_NATIVE_HDR_SURFACE_CAPABILITIES_AMD: u32 = 1000213000;
pub const STRUCTURE_TYPE_SWAPCHAIN_DISPLAY_NATIVE_HDR_CREATE_INFO_AMD: u32 = 1000213001;
pub const STRUCTURE_TYPE_IMAGEPIPE_SURFACE_CREATE_INFO_FUCHSIA: u32 = 1000214000;
pub const STRUCTURE_TYPE_METAL_SURFACE_CREATE_INFO_EXT: u32 = 1000217000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_FEATURES_EXT: u32 = 1000218000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_PROPERTIES_EXT: u32 = 1000218001;
pub const STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT: u32 = 1000218002;
pub const STRUCTURE_TYPE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_INFO_EXT: u32 = 1000044007;
pub const STRUCTURE_TYPE_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR: u32 = 1000226000;
pub const STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_STATE_CREATE_INFO_KHR: u32 = 1000226001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_PROPERTIES_KHR: u32 = 1000226002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_FEATURES_KHR: u32 = 1000226003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_KHR: u32 = 1000226004;
pub const STRUCTURE_TYPE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR: u32 = 1000044006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_2_AMD: u32 = 1000227000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COHERENT_MEMORY_FEATURES_AMD: u32 = 1000229000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CONSTANT_DATA_FEATURES_KHR: u32 = 1000231000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ABORT_FEATURES_KHR: u32 = 1000233000;
pub const STRUCTURE_TYPE_DEVICE_FAULT_SHADER_ABORT_MESSAGE_INFO_KHR: u32 = 1000233001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ABORT_PROPERTIES_KHR: u32 = 1000233002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_ATOMIC_INT64_FEATURES_EXT: u32 = 1000234000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_QUAD_CONTROL_FEATURES_KHR: u32 = 1000235000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT: u32 = 1000237000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PRIORITY_FEATURES_EXT: u32 = 1000238000;
pub const STRUCTURE_TYPE_MEMORY_PRIORITY_ALLOCATE_INFO_EXT: u32 = 1000238001;
pub const STRUCTURE_TYPE_SURFACE_PROTECTED_CAPABILITIES_KHR: u32 = 1000239000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEDICATED_ALLOCATION_IMAGE_ALIASING_FEATURES_NV: u32 = 1000240000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES_EXT: u32 = 1000244000;
pub const STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_CREATE_INFO_EXT: u32 = 1000244002;
pub const STRUCTURE_TYPE_VALIDATION_FEATURES_EXT: u32 = 1000247000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR: u32 = 1000248000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_NV: u32 = 1000249000;
pub const STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_NV: u32 = 1000249001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_NV: u32 = 1000249002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COVERAGE_REDUCTION_MODE_FEATURES_NV: u32 = 1000250000;
pub const STRUCTURE_TYPE_PIPELINE_COVERAGE_REDUCTION_STATE_CREATE_INFO_NV: u32 = 1000250001;
pub const STRUCTURE_TYPE_FRAMEBUFFER_MIXED_SAMPLES_COMBINATION_NV: u32 = 1000250002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_INTERLOCK_FEATURES_EXT: u32 = 1000251000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_IMAGE_ARRAYS_FEATURES_EXT: u32 = 1000252000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_FEATURES_EXT: u32 = 1000254000;
pub const STRUCTURE_TYPE_PIPELINE_RASTERIZATION_PROVOKING_VERTEX_STATE_CREATE_INFO_EXT: u32 = 1000254001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_PROPERTIES_EXT: u32 = 1000254002;
pub const STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT: u32 = 1000255000;
pub const STRUCTURE_TYPE_SURFACE_CAPABILITIES_FULL_SCREEN_EXCLUSIVE_EXT: u32 = 1000255002;
pub const STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_WIN32_INFO_EXT: u32 = 1000255001;
pub const STRUCTURE_TYPE_HEADLESS_SURFACE_CREATE_INFO_EXT: u32 = 1000256000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_FEATURES_EXT: u32 = 1000260000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_FEATURES_EXT: u32 = 1000267000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_EXECUTABLE_PROPERTIES_FEATURES_KHR: u32 = 1000269000;
pub const STRUCTURE_TYPE_PIPELINE_INFO_KHR: u32 = 1000269001;
pub const STRUCTURE_TYPE_PIPELINE_EXECUTABLE_PROPERTIES_KHR: u32 = 1000269002;
pub const STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INFO_KHR: u32 = 1000269003;
pub const STRUCTURE_TYPE_PIPELINE_EXECUTABLE_STATISTIC_KHR: u32 = 1000269004;
pub const STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INTERNAL_REPRESENTATION_KHR: u32 = 1000269005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_FEATURES_EXT: u32 = 1000272000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_PROPERTIES_EXT: u32 = 1000272001;
pub const STRUCTURE_TYPE_MEMORY_MAP_PLACED_INFO_EXT: u32 = 1000272002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_2_FEATURES_EXT: u32 = 1000273000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_NV: u32 = 1000277000;
pub const STRUCTURE_TYPE_GRAPHICS_SHADER_GROUP_CREATE_INFO_NV: u32 = 1000277001;
pub const STRUCTURE_TYPE_GRAPHICS_PIPELINE_SHADER_GROUPS_CREATE_INFO_NV: u32 = 1000277002;
pub const STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_NV: u32 = 1000277003;
pub const STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_NV: u32 = 1000277004;
pub const STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_NV: u32 = 1000277005;
pub const STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_NV: u32 = 1000277006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_NV: u32 = 1000277007;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_INHERITED_VIEWPORT_SCISSOR_FEATURES_NV: u32 = 1000278000;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_VIEWPORT_SCISSOR_INFO_NV: u32 = 1000278001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_FEATURES_EXT: u32 = 1000281000;
pub const STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDER_PASS_TRANSFORM_INFO_QCOM: u32 = 1000282000;
pub const STRUCTURE_TYPE_RENDER_PASS_TRANSFORM_BEGIN_INFO_QCOM: u32 = 1000282001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_BIAS_CONTROL_FEATURES_EXT: u32 = 1000283000;
pub const STRUCTURE_TYPE_DEPTH_BIAS_INFO_EXT: u32 = 1000283001;
pub const STRUCTURE_TYPE_DEPTH_BIAS_REPRESENTATION_INFO_EXT: u32 = 1000283002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_MEMORY_REPORT_FEATURES_EXT: u32 = 1000284000;
pub const STRUCTURE_TYPE_DEVICE_DEVICE_MEMORY_REPORT_CREATE_INFO_EXT: u32 = 1000284001;
pub const STRUCTURE_TYPE_DEVICE_MEMORY_REPORT_CALLBACK_DATA_EXT: u32 = 1000284002;
pub const STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_CREATE_INFO_EXT: u32 = 1000287000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_PROPERTIES_EXT: u32 = 1000287001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_FEATURES_EXT: u32 = 1000287002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_3D_FEATURES_EXT: u32 = 1000288000;
pub const STRUCTURE_TYPE_PIPELINE_LIBRARY_CREATE_INFO_KHR: u32 = 1000290000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_BARRIER_FEATURES_NV: u32 = 1000292000;
pub const STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_BARRIER_NV: u32 = 1000292001;
pub const STRUCTURE_TYPE_SWAPCHAIN_PRESENT_BARRIER_CREATE_INFO_NV: u32 = 1000292002;
pub const STRUCTURE_TYPE_PRESENT_ID_KHR: u32 = 1000294000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR: u32 = 1000294001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_INFO_KHR: u32 = 1000299000;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_INFO_KHR: u32 = 1000299001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_LAYER_INFO_KHR: u32 = 1000299002;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_CAPABILITIES_KHR: u32 = 1000299003;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_USAGE_INFO_KHR: u32 = 1000299004;
pub const STRUCTURE_TYPE_QUERY_POOL_VIDEO_ENCODE_FEEDBACK_CREATE_INFO_KHR: u32 = 1000299005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR: u32 = 1000299006;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_PROPERTIES_KHR: u32 = 1000299007;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR: u32 = 1000299008;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_GET_INFO_KHR: u32 = 1000299009;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_FEEDBACK_INFO_KHR: u32 = 1000299010;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DIAGNOSTICS_CONFIG_FEATURES_NV: u32 = 1000300000;
pub const STRUCTURE_TYPE_DEVICE_DIAGNOSTICS_CONFIG_CREATE_INFO_NV: u32 = 1000300001;
pub const STRUCTURE_TYPE_PERF_HINT_INFO_QCOM: u32 = 1000302000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_QUEUE_PERF_HINT_FEATURES_QCOM: u32 = 1000302001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_QUEUE_PERF_HINT_PROPERTIES_QCOM: u32 = 1000302002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_3_FEATURES_QCOM: u32 = 1000303000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MULTIPLE_WAIT_QUEUES_FEATURES_QCOM: u32 = 1000304000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MULTIPLE_WAIT_QUEUES_PROPERTIES_QCOM: u32 = 1000304001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SPLIT_BARRIER_FEATURES_EXT: u32 = 1000305000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SPLIT_BARRIER_PROPERTIES_EXT: u32 = 1000305001;
pub const STRUCTURE_TYPE_CUDA_MODULE_CREATE_INFO_NV: u32 = 1000307000;
pub const STRUCTURE_TYPE_CUDA_FUNCTION_CREATE_INFO_NV: u32 = 1000307001;
pub const STRUCTURE_TYPE_CUDA_LAUNCH_INFO_NV: u32 = 1000307002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_FEATURES_NV: u32 = 1000307003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_PROPERTIES_NV: u32 = 1000307004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_FEATURES_QCOM: u32 = 1000309000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_PROPERTIES_QCOM: u32 = 1000309001;
pub const STRUCTURE_TYPE_RENDER_PASS_TILE_SHADING_CREATE_INFO_QCOM: u32 = 1000309002;
pub const STRUCTURE_TYPE_PER_TILE_BEGIN_INFO_QCOM: u32 = 1000309003;
pub const STRUCTURE_TYPE_PER_TILE_END_INFO_QCOM: u32 = 1000309004;
pub const STRUCTURE_TYPE_DISPATCH_TILE_INFO_QCOM: u32 = 1000309005;
pub const STRUCTURE_TYPE_QUERY_LOW_LATENCY_SUPPORT_NV: u32 = 1000310000;
pub const STRUCTURE_TYPE_EXPORT_METAL_OBJECT_CREATE_INFO_EXT: u32 = 1000311000;
pub const STRUCTURE_TYPE_EXPORT_METAL_OBJECTS_INFO_EXT: u32 = 1000311001;
pub const STRUCTURE_TYPE_EXPORT_METAL_DEVICE_INFO_EXT: u32 = 1000311002;
pub const STRUCTURE_TYPE_EXPORT_METAL_COMMAND_QUEUE_INFO_EXT: u32 = 1000311003;
pub const STRUCTURE_TYPE_EXPORT_METAL_BUFFER_INFO_EXT: u32 = 1000311004;
pub const STRUCTURE_TYPE_IMPORT_METAL_BUFFER_INFO_EXT: u32 = 1000311005;
pub const STRUCTURE_TYPE_EXPORT_METAL_TEXTURE_INFO_EXT: u32 = 1000311006;
pub const STRUCTURE_TYPE_IMPORT_METAL_TEXTURE_INFO_EXT: u32 = 1000311007;
pub const STRUCTURE_TYPE_EXPORT_METAL_IO_SURFACE_INFO_EXT: u32 = 1000311008;
pub const STRUCTURE_TYPE_IMPORT_METAL_IO_SURFACE_INFO_EXT: u32 = 1000311009;
pub const STRUCTURE_TYPE_EXPORT_METAL_SHARED_EVENT_INFO_EXT: u32 = 1000311010;
pub const STRUCTURE_TYPE_IMPORT_METAL_SHARED_EVENT_INFO_EXT: u32 = 1000311011;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_PROPERTIES_EXT: u32 = 1000316000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_DENSITY_MAP_PROPERTIES_EXT: u32 = 1000316001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_FEATURES_EXT: u32 = 1000316002;
pub const STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT: u32 = 1000316003;
pub const STRUCTURE_TYPE_DESCRIPTOR_GET_INFO_EXT: u32 = 1000316004;
pub const STRUCTURE_TYPE_BUFFER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT: u32 = 1000316005;
pub const STRUCTURE_TYPE_IMAGE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT: u32 = 1000316006;
pub const STRUCTURE_TYPE_IMAGE_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_EXT: u32 = 1000316007;
pub const STRUCTURE_TYPE_SAMPLER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT: u32 = 1000316008;
pub const STRUCTURE_TYPE_OPAQUE_CAPTURE_DESCRIPTOR_DATA_CREATE_INFO_EXT: u32 = 1000316010;
pub const STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_INFO_EXT: u32 = 1000316011;
pub const STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_PUSH_DESCRIPTOR_BUFFER_HANDLE_EXT: u32 = 1000316012;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT: u32 = 1000316009;
pub const STRUCTURE_TYPE_DEVICE_MEMORY_COPY_KHR: u32 = 1000318000;
pub const STRUCTURE_TYPE_COPY_DEVICE_MEMORY_INFO_KHR: u32 = 1000318001;
pub const STRUCTURE_TYPE_DEVICE_MEMORY_IMAGE_COPY_KHR: u32 = 1000318002;
pub const STRUCTURE_TYPE_COPY_DEVICE_MEMORY_IMAGE_INFO_KHR: u32 = 1000318003;
pub const STRUCTURE_TYPE_MEMORY_RANGE_BARRIERS_INFO_KHR: u32 = 1000318004;
pub const STRUCTURE_TYPE_MEMORY_RANGE_BARRIER_KHR: u32 = 1000318005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_ADDRESS_COMMANDS_FEATURES_KHR: u32 = 1000318006;
pub const STRUCTURE_TYPE_BIND_INDEX_BUFFER_3_INFO_KHR: u32 = 1000318007;
pub const STRUCTURE_TYPE_BIND_VERTEX_BUFFER_3_INFO_KHR: u32 = 1000318008;
pub const STRUCTURE_TYPE_DRAW_INDIRECT_2_INFO_KHR: u32 = 1000318009;
pub const STRUCTURE_TYPE_DRAW_INDIRECT_COUNT_2_INFO_KHR: u32 = 1000318010;
pub const STRUCTURE_TYPE_DISPATCH_INDIRECT_2_INFO_KHR: u32 = 1000318011;
pub const STRUCTURE_TYPE_CONDITIONAL_RENDERING_BEGIN_INFO_2_EXT: u32 = 1000318012;
pub const STRUCTURE_TYPE_BIND_TRANSFORM_FEEDBACK_BUFFER_2_INFO_EXT: u32 = 1000318013;
pub const STRUCTURE_TYPE_MEMORY_MARKER_INFO_AMD: u32 = 1000318014;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_2_KHR: u32 = 1000318015;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_FEATURES_EXT: u32 = 1000320000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_PROPERTIES_EXT: u32 = 1000320001;
pub const STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT: u32 = 1000320002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_FEATURES_AMD: u32 = 1000321000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_FEATURES_KHR: u32 = 1000203000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_PROPERTIES_KHR: u32 = 1000322000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_FEATURES_KHR: u32 = 1000323000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_PROPERTIES_NV: u32 = 1000326000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_FEATURES_NV: u32 = 1000326001;
pub const STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_ENUM_STATE_CREATE_INFO_NV: u32 = 1000326002;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_MOTION_TRIANGLES_DATA_NV: u32 = 1000327000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MOTION_BLUR_FEATURES_NV: u32 = 1000327001;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MOTION_INFO_NV: u32 = 1000327002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_EXT: u32 = 1000328000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_EXT: u32 = 1000328001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_2_PLANE_444_FORMATS_FEATURES_EXT: u32 = 1000330000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_FEATURES_EXT: u32 = 1000332000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_PROPERTIES_EXT: u32 = 1000332001;
pub const STRUCTURE_TYPE_COPY_COMMAND_TRANSFORM_INFO_QCOM: u32 = 1000333000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_FEATURES_KHR: u32 = 1000336000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_FEATURES_EXT: u32 = 1000338000;
pub const STRUCTURE_TYPE_IMAGE_COMPRESSION_CONTROL_EXT: u32 = 1000338001;
pub const STRUCTURE_TYPE_IMAGE_COMPRESSION_PROPERTIES_EXT: u32 = 1000338004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_FEATURES_EXT: u32 = 1000339000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_4444_FORMATS_FEATURES_EXT: u32 = 1000340000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_FEATURES_EXT: u32 = 1000341000;
pub const STRUCTURE_TYPE_DEVICE_FAULT_COUNTS_EXT: u32 = 1000341001;
pub const STRUCTURE_TYPE_DEVICE_FAULT_INFO_EXT: u32 = 1000341002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RGBA10X6_FORMATS_FEATURES_EXT: u32 = 1000344000;
pub const STRUCTURE_TYPE_DIRECTFB_SURFACE_CREATE_INFO_EXT: u32 = 1000346000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_INPUT_DYNAMIC_STATE_FEATURES_EXT: u32 = 1000352000;
pub const STRUCTURE_TYPE_VERTEX_INPUT_BINDING_DESCRIPTION_2_EXT: u32 = 1000352001;
pub const STRUCTURE_TYPE_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_2_EXT: u32 = 1000352002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DRM_PROPERTIES_EXT: u32 = 1000353000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ADDRESS_BINDING_REPORT_FEATURES_EXT: u32 = 1000354000;
pub const STRUCTURE_TYPE_DEVICE_ADDRESS_BINDING_CALLBACK_DATA_EXT: u32 = 1000354001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_CONTROL_FEATURES_EXT: u32 = 1000355000;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLIP_CONTROL_CREATE_INFO_EXT: u32 = 1000355001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVE_TOPOLOGY_LIST_RESTART_FEATURES_EXT: u32 = 1000356000;
pub const STRUCTURE_TYPE_IMPORT_MEMORY_ZIRCON_HANDLE_INFO_FUCHSIA: u32 = 1000364000;
pub const STRUCTURE_TYPE_MEMORY_ZIRCON_HANDLE_PROPERTIES_FUCHSIA: u32 = 1000364001;
pub const STRUCTURE_TYPE_MEMORY_GET_ZIRCON_HANDLE_INFO_FUCHSIA: u32 = 1000364002;
pub const STRUCTURE_TYPE_IMPORT_SEMAPHORE_ZIRCON_HANDLE_INFO_FUCHSIA: u32 = 1000365000;
pub const STRUCTURE_TYPE_SEMAPHORE_GET_ZIRCON_HANDLE_INFO_FUCHSIA: u32 = 1000365001;
pub const STRUCTURE_TYPE_BUFFER_COLLECTION_CREATE_INFO_FUCHSIA: u32 = 1000366000;
pub const STRUCTURE_TYPE_IMPORT_MEMORY_BUFFER_COLLECTION_FUCHSIA: u32 = 1000366001;
pub const STRUCTURE_TYPE_BUFFER_COLLECTION_IMAGE_CREATE_INFO_FUCHSIA: u32 = 1000366002;
pub const STRUCTURE_TYPE_BUFFER_COLLECTION_PROPERTIES_FUCHSIA: u32 = 1000366003;
pub const STRUCTURE_TYPE_BUFFER_CONSTRAINTS_INFO_FUCHSIA: u32 = 1000366004;
pub const STRUCTURE_TYPE_BUFFER_COLLECTION_BUFFER_CREATE_INFO_FUCHSIA: u32 = 1000366005;
pub const STRUCTURE_TYPE_IMAGE_CONSTRAINTS_INFO_FUCHSIA: u32 = 1000366006;
pub const STRUCTURE_TYPE_IMAGE_FORMAT_CONSTRAINTS_INFO_FUCHSIA: u32 = 1000366007;
pub const STRUCTURE_TYPE_SYSMEM_COLOR_SPACE_FUCHSIA: u32 = 1000366008;
pub const STRUCTURE_TYPE_BUFFER_COLLECTION_CONSTRAINTS_INFO_FUCHSIA: u32 = 1000366009;
pub const STRUCTURE_TYPE_SUBPASS_SHADING_PIPELINE_CREATE_INFO_HUAWEI: u32 = 1000369000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_FEATURES_HUAWEI: u32 = 1000369001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_PROPERTIES_HUAWEI: u32 = 1000369002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_INVOCATION_MASK_FEATURES_HUAWEI: u32 = 1000370000;
pub const STRUCTURE_TYPE_MEMORY_GET_REMOTE_ADDRESS_INFO_NV: u32 = 1000371000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_RDMA_FEATURES_NV: u32 = 1000371001;
pub const STRUCTURE_TYPE_PIPELINE_PROPERTIES_IDENTIFIER_EXT: u32 = 1000372000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROPERTIES_FEATURES_EXT: u32 = 1000372001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAME_BOUNDARY_FEATURES_EXT: u32 = 1000375000;
pub const STRUCTURE_TYPE_FRAME_BOUNDARY_EXT: u32 = 1000375001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_FEATURES_EXT: u32 = 1000376000;
pub const STRUCTURE_TYPE_SUBPASS_RESOLVE_PERFORMANCE_QUERY_EXT: u32 = 1000376001;
pub const STRUCTURE_TYPE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_INFO_EXT: u32 = 1000376002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_2_FEATURES_EXT: u32 = 1000377000;
pub const STRUCTURE_TYPE_SCREEN_SURFACE_CREATE_INFO_QNX: u32 = 1000378000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COLOR_WRITE_ENABLE_FEATURES_EXT: u32 = 1000381000;
pub const STRUCTURE_TYPE_PIPELINE_COLOR_WRITE_CREATE_INFO_EXT: u32 = 1000381001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVES_GENERATED_QUERY_FEATURES_EXT: u32 = 1000382000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MAINTENANCE_1_FEATURES_KHR: u32 = 1000386000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNTYPED_POINTERS_FEATURES_KHR: u32 = 1000387000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_RGB_CONVERSION_FEATURES_VALVE: u32 = 1000390000;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_RGB_CONVERSION_CAPABILITIES_VALVE: u32 = 1000390001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_PROFILE_RGB_CONVERSION_INFO_VALVE: u32 = 1000390002;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_RGB_CONVERSION_CREATE_INFO_VALVE: u32 = 1000390003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_MIN_LOD_FEATURES_EXT: u32 = 1000391000;
pub const STRUCTURE_TYPE_IMAGE_VIEW_MIN_LOD_CREATE_INFO_EXT: u32 = 1000391001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_FEATURES_EXT: u32 = 1000392000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_PROPERTIES_EXT: u32 = 1000392001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_2D_VIEW_OF_3D_FEATURES_EXT: u32 = 1000393000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_FEATURES_EXT: u32 = 1000395000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_PROPERTIES_EXT: u32 = 1000395001;
pub const STRUCTURE_TYPE_MICROMAP_BUILD_INFO_EXT: u32 = 1000396000;
pub const STRUCTURE_TYPE_MICROMAP_VERSION_INFO_EXT: u32 = 1000396001;
pub const STRUCTURE_TYPE_COPY_MICROMAP_INFO_EXT: u32 = 1000396002;
pub const STRUCTURE_TYPE_COPY_MICROMAP_TO_MEMORY_INFO_EXT: u32 = 1000396003;
pub const STRUCTURE_TYPE_COPY_MEMORY_TO_MICROMAP_INFO_EXT: u32 = 1000396004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_FEATURES_EXT: u32 = 1000396005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_PROPERTIES_EXT: u32 = 1000396006;
pub const STRUCTURE_TYPE_MICROMAP_CREATE_INFO_EXT: u32 = 1000396007;
pub const STRUCTURE_TYPE_MICROMAP_BUILD_SIZES_INFO_EXT: u32 = 1000396008;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_OPACITY_MICROMAP_EXT: u32 = 1000396009;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_FEATURES_NV: u32 = 1000397000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_PROPERTIES_NV: u32 = 1000397001;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_DISPLACEMENT_MICROMAP_NV: u32 = 1000397002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_FEATURES_HUAWEI: u32 = 1000404000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_PROPERTIES_HUAWEI: u32 = 1000404001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_VRS_FEATURES_HUAWEI: u32 = 1000404002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_BORDER_COLOR_SWIZZLE_FEATURES_EXT: u32 = 1000411000;
pub const STRUCTURE_TYPE_SAMPLER_BORDER_COLOR_COMPONENT_MAPPING_CREATE_INFO_EXT: u32 = 1000411001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PAGEABLE_DEVICE_LOCAL_MEMORY_FEATURES_EXT: u32 = 1000412000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_ARM: u32 = 1000415000;
pub const STRUCTURE_TYPE_DEVICE_QUEUE_SHADER_CORE_CONTROL_CREATE_INFO_ARM: u32 = 1000417000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_FEATURES_ARM: u32 = 1000417001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_PROPERTIES_ARM: u32 = 1000417002;
pub const STRUCTURE_TYPE_DISPATCH_PARAMETERS_ARM: u32 = 1000417003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_DISPATCH_PARAMETERS_PROPERTIES_ARM: u32 = 1000417004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_SLICED_VIEW_OF_3D_FEATURES_EXT: u32 = 1000418000;
pub const STRUCTURE_TYPE_IMAGE_VIEW_SLICED_CREATE_INFO_EXT: u32 = 1000418001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_SET_HOST_MAPPING_FEATURES_VALVE: u32 = 1000420000;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_BINDING_REFERENCE_VALVE: u32 = 1000420001;
pub const STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_HOST_MAPPING_INFO_VALVE: u32 = 1000420002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_NON_SEAMLESS_CUBE_MAP_FEATURES_EXT: u32 = 1000422000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_FEATURES_ARM: u32 = 1000424000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_PROPERTIES_ARM: u32 = 1000424001;
pub const STRUCTURE_TYPE_RENDER_PASS_STRIPE_BEGIN_INFO_ARM: u32 = 1000424002;
pub const STRUCTURE_TYPE_RENDER_PASS_STRIPE_INFO_ARM: u32 = 1000424003;
pub const STRUCTURE_TYPE_RENDER_PASS_STRIPE_SUBMIT_INFO_ARM: u32 = 1000424004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_NV: u32 = 1000426000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_COMPUTE_FEATURES_NV: u32 = 1000428000;
pub const STRUCTURE_TYPE_COMPUTE_PIPELINE_INDIRECT_BUFFER_INFO_NV: u32 = 1000428001;
pub const STRUCTURE_TYPE_PIPELINE_INDIRECT_DEVICE_ADDRESS_INFO_NV: u32 = 1000428002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_LINEAR_SWEPT_SPHERES_FEATURES_NV: u32 = 1000429008;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_LINEAR_SWEPT_SPHERES_DATA_NV: u32 = 1000429009;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_SPHERES_DATA_NV: u32 = 1000429010;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LINEAR_COLOR_ATTACHMENT_FEATURES_NV: u32 = 1000430000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MAXIMAL_RECONVERGENCE_FEATURES_KHR: u32 = 1000434000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_FEATURES_EXT: u32 = 1000437000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_FEATURES_QCOM: u32 = 1000440000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_PROPERTIES_QCOM: u32 = 1000440001;
pub const STRUCTURE_TYPE_IMAGE_VIEW_SAMPLE_WEIGHT_CREATE_INFO_QCOM: u32 = 1000440002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_FEATURES_EXT: u32 = 1000451000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_PROPERTIES_EXT: u32 = 1000451001;
pub const STRUCTURE_TYPE_NATIVE_BUFFER_USAGE_OHOS: u32 = 1000452000;
pub const STRUCTURE_TYPE_NATIVE_BUFFER_PROPERTIES_OHOS: u32 = 1000452001;
pub const STRUCTURE_TYPE_NATIVE_BUFFER_FORMAT_PROPERTIES_OHOS: u32 = 1000452002;
pub const STRUCTURE_TYPE_IMPORT_NATIVE_BUFFER_INFO_OHOS: u32 = 1000452003;
pub const STRUCTURE_TYPE_MEMORY_GET_NATIVE_BUFFER_INFO_OHOS: u32 = 1000452004;
pub const STRUCTURE_TYPE_EXTERNAL_FORMAT_OHOS: u32 = 1000452005;
pub const STRUCTURE_TYPE_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_EXT: u32 = 1000453000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_FEATURES_EXT: u32 = 1000455000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_PROPERTIES_EXT: u32 = 1000455001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_MERGE_FEEDBACK_FEATURES_EXT: u32 = 1000458000;
pub const STRUCTURE_TYPE_RENDER_PASS_CREATION_CONTROL_EXT: u32 = 1000458001;
pub const STRUCTURE_TYPE_RENDER_PASS_CREATION_FEEDBACK_CREATE_INFO_EXT: u32 = 1000458002;
pub const STRUCTURE_TYPE_RENDER_PASS_SUBPASS_FEEDBACK_CREATE_INFO_EXT: u32 = 1000458003;
pub const STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_INFO_LUNARG: u32 = 1000459000;
pub const STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_LIST_LUNARG: u32 = 1000459001;
pub const STRUCTURE_TYPE_TENSOR_CREATE_INFO_ARM: u32 = 1000460000;
pub const STRUCTURE_TYPE_TENSOR_VIEW_CREATE_INFO_ARM: u32 = 1000460001;
pub const STRUCTURE_TYPE_BIND_TENSOR_MEMORY_INFO_ARM: u32 = 1000460002;
pub const STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_TENSOR_ARM: u32 = 1000460003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_PROPERTIES_ARM: u32 = 1000460004;
pub const STRUCTURE_TYPE_TENSOR_FORMAT_PROPERTIES_ARM: u32 = 1000460005;
pub const STRUCTURE_TYPE_TENSOR_DESCRIPTION_ARM: u32 = 1000460006;
pub const STRUCTURE_TYPE_TENSOR_MEMORY_REQUIREMENTS_INFO_ARM: u32 = 1000460007;
pub const STRUCTURE_TYPE_TENSOR_MEMORY_BARRIER_ARM: u32 = 1000460008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_FEATURES_ARM: u32 = 1000460009;
pub const STRUCTURE_TYPE_DEVICE_TENSOR_MEMORY_REQUIREMENTS_ARM: u32 = 1000460010;
pub const STRUCTURE_TYPE_COPY_TENSOR_INFO_ARM: u32 = 1000460011;
pub const STRUCTURE_TYPE_TENSOR_COPY_ARM: u32 = 1000460012;
pub const STRUCTURE_TYPE_TENSOR_DEPENDENCY_INFO_ARM: u32 = 1000460013;
pub const STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO_TENSOR_ARM: u32 = 1000460014;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_TENSOR_INFO_ARM: u32 = 1000460015;
pub const STRUCTURE_TYPE_EXTERNAL_TENSOR_PROPERTIES_ARM: u32 = 1000460016;
pub const STRUCTURE_TYPE_EXTERNAL_MEMORY_TENSOR_CREATE_INFO_ARM: u32 = 1000460017;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_FEATURES_ARM: u32 = 1000460018;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_PROPERTIES_ARM: u32 = 1000460019;
pub const STRUCTURE_TYPE_DESCRIPTOR_GET_TENSOR_INFO_ARM: u32 = 1000460020;
pub const STRUCTURE_TYPE_TENSOR_CAPTURE_DESCRIPTOR_DATA_INFO_ARM: u32 = 1000460021;
pub const STRUCTURE_TYPE_TENSOR_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_ARM: u32 = 1000460022;
pub const STRUCTURE_TYPE_FRAME_BOUNDARY_TENSORS_ARM: u32 = 1000460023;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_FEATURES_EXT: u32 = 1000462000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_PROPERTIES_EXT: u32 = 1000462001;
pub const STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_MODULE_IDENTIFIER_CREATE_INFO_EXT: u32 = 1000462002;
pub const STRUCTURE_TYPE_SHADER_MODULE_IDENTIFIER_EXT: u32 = 1000462003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_FEATURES_EXT: u32 = 1000342000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_FEATURES_NV: u32 = 1000464000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_PROPERTIES_NV: u32 = 1000464001;
pub const STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_INFO_NV: u32 = 1000464002;
pub const STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_PROPERTIES_NV: u32 = 1000464003;
pub const STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_INFO_NV: u32 = 1000464004;
pub const STRUCTURE_TYPE_OPTICAL_FLOW_EXECUTE_INFO_NV: u32 = 1000464005;
pub const STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_PRIVATE_DATA_INFO_NV: u32 = 1000464010;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_DITHERING_FEATURES_EXT: u32 = 1000465000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_FEATURES_ANDROID: u32 = 1000468000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_PROPERTIES_ANDROID: u32 = 1000468001;
pub const STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_RESOLVE_PROPERTIES_ANDROID: u32 = 1000468002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ANTI_LAG_FEATURES_AMD: u32 = 1000476000;
pub const STRUCTURE_TYPE_ANTI_LAG_DATA_AMD: u32 = 1000476001;
pub const STRUCTURE_TYPE_ANTI_LAG_PRESENTATION_INFO_AMD: u32 = 1000476002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DENSE_GEOMETRY_FORMAT_FEATURES_AMDX: u32 = 1000478000;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DENSE_GEOMETRY_FORMAT_TRIANGLES_DATA_AMDX: u32 = 1000478001;
pub const STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_ID_2_KHR: u32 = 1000479000;
pub const STRUCTURE_TYPE_PRESENT_ID_2_KHR: u32 = 1000479001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_2_FEATURES_KHR: u32 = 1000479002;
pub const STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_WAIT_2_KHR: u32 = 1000480000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_2_FEATURES_KHR: u32 = 1000480001;
pub const STRUCTURE_TYPE_PRESENT_WAIT_2_INFO_KHR: u32 = 1000480002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR: u32 = 1000481000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_FEATURES_EXT: u32 = 1000482000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_PROPERTIES_EXT: u32 = 1000482001;
pub const STRUCTURE_TYPE_SHADER_CREATE_INFO_EXT: u32 = 1000482002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_FEATURES_KHR: u32 = 1000483000;
pub const STRUCTURE_TYPE_PIPELINE_BINARY_CREATE_INFO_KHR: u32 = 1000483001;
pub const STRUCTURE_TYPE_PIPELINE_BINARY_INFO_KHR: u32 = 1000483002;
pub const STRUCTURE_TYPE_PIPELINE_BINARY_KEY_KHR: u32 = 1000483003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_PROPERTIES_KHR: u32 = 1000483004;
pub const STRUCTURE_TYPE_RELEASE_CAPTURED_PIPELINE_DATA_INFO_KHR: u32 = 1000483005;
pub const STRUCTURE_TYPE_PIPELINE_BINARY_DATA_INFO_KHR: u32 = 1000483006;
pub const STRUCTURE_TYPE_PIPELINE_CREATE_INFO_KHR: u32 = 1000483007;
pub const STRUCTURE_TYPE_DEVICE_PIPELINE_BINARY_INTERNAL_CACHE_CONTROL_KHR: u32 = 1000483008;
pub const STRUCTURE_TYPE_PIPELINE_BINARY_HANDLES_INFO_KHR: u32 = 1000483009;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_PROPERTIES_FEATURES_QCOM: u32 = 1000484000;
pub const STRUCTURE_TYPE_TILE_PROPERTIES_QCOM: u32 = 1000484001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_AMIGO_PROFILING_FEATURES_SEC: u32 = 1000485000;
pub const STRUCTURE_TYPE_AMIGO_PROFILING_SUBMIT_INFO_SEC: u32 = 1000485001;
pub const STRUCTURE_TYPE_SURFACE_PRESENT_MODE_KHR: u32 = 1000274000;
pub const STRUCTURE_TYPE_SURFACE_PRESENT_SCALING_CAPABILITIES_KHR: u32 = 1000274001;
pub const STRUCTURE_TYPE_SURFACE_PRESENT_MODE_COMPATIBILITY_KHR: u32 = 1000274002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SWAPCHAIN_MAINTENANCE_1_FEATURES_KHR: u32 = 1000275000;
pub const STRUCTURE_TYPE_SWAPCHAIN_PRESENT_FENCE_INFO_KHR: u32 = 1000275001;
pub const STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODES_CREATE_INFO_KHR: u32 = 1000275002;
pub const STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODE_INFO_KHR: u32 = 1000275003;
pub const STRUCTURE_TYPE_SWAPCHAIN_PRESENT_SCALING_CREATE_INFO_KHR: u32 = 1000275004;
pub const STRUCTURE_TYPE_RELEASE_SWAPCHAIN_IMAGES_INFO_KHR: u32 = 1000275005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_VIEWPORTS_FEATURES_QCOM: u32 = 1000488000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_NV: u32 = 1000490000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_NV: u32 = 1000490001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_FEATURES_NV: u32 = 1000491000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_PROPERTIES_NV: u32 = 1000491001;
pub const STRUCTURE_TYPE_COOPERATIVE_VECTOR_PROPERTIES_NV: u32 = 1000491002;
pub const STRUCTURE_TYPE_CONVERT_COOPERATIVE_VECTOR_MATRIX_INFO_NV: u32 = 1000491004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_FEATURES_NV: u32 = 1000492000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_PROPERTIES_NV: u32 = 1000492001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MUTABLE_DESCRIPTOR_TYPE_FEATURES_EXT: u32 = 1000351000;
pub const STRUCTURE_TYPE_MUTABLE_DESCRIPTOR_TYPE_CREATE_INFO_EXT: u32 = 1000351002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_FEATURES_EXT: u32 = 1000495000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_PROPERTIES_EXT: u32 = 1000495001;
pub const STRUCTURE_TYPE_LAYER_SETTINGS_CREATE_INFO_EXT: u32 = 1000496000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_FEATURES_ARM: u32 = 1000497000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_PROPERTIES_ARM: u32 = 1000497001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_FEATURES_EXT: u32 = 1000499000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_INTERNALLY_SYNCHRONIZED_QUEUES_FEATURES_KHR: u32 = 1000504000;
pub const STRUCTURE_TYPE_LATENCY_SLEEP_MODE_INFO_NV: u32 = 1000505000;
pub const STRUCTURE_TYPE_LATENCY_SLEEP_INFO_NV: u32 = 1000505001;
pub const STRUCTURE_TYPE_SET_LATENCY_MARKER_INFO_NV: u32 = 1000505002;
pub const STRUCTURE_TYPE_GET_LATENCY_MARKER_INFO_NV: u32 = 1000505003;
pub const STRUCTURE_TYPE_LATENCY_TIMINGS_FRAME_REPORT_NV: u32 = 1000505004;
pub const STRUCTURE_TYPE_LATENCY_SUBMISSION_PRESENT_ID_NV: u32 = 1000505005;
pub const STRUCTURE_TYPE_OUT_OF_BAND_QUEUE_TYPE_INFO_NV: u32 = 1000505006;
pub const STRUCTURE_TYPE_SWAPCHAIN_LATENCY_CREATE_INFO_NV: u32 = 1000505007;
pub const STRUCTURE_TYPE_LATENCY_SURFACE_CAPABILITIES_NV: u32 = 1000505008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_KHR: u32 = 1000506000;
pub const STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_KHR: u32 = 1000506001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_KHR: u32 = 1000506002;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CREATE_INFO_ARM: u32 = 1000507000;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_CREATE_INFO_ARM: u32 = 1000507001;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_RESOURCE_INFO_ARM: u32 = 1000507002;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_ARM: u32 = 1000507003;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_MEMORY_REQUIREMENTS_INFO_ARM: u32 = 1000507004;
pub const STRUCTURE_TYPE_BIND_DATA_GRAPH_PIPELINE_SESSION_MEMORY_INFO_ARM: u32 = 1000507005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_FEATURES_ARM: u32 = 1000507006;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SHADER_MODULE_CREATE_INFO_ARM: u32 = 1000507007;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_PROPERTY_QUERY_RESULT_ARM: u32 = 1000507008;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_INFO_ARM: u32 = 1000507009;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_COMPILER_CONTROL_CREATE_INFO_ARM: u32 = 1000507010;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENTS_INFO_ARM: u32 = 1000507011;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENT_ARM: u32 = 1000507012;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_IDENTIFIER_CREATE_INFO_ARM: u32 = 1000507013;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_DISPATCH_INFO_ARM: u32 = 1000507014;
pub const STRUCTURE_TYPE_DATA_GRAPH_PROCESSING_ENGINE_CREATE_INFO_ARM: u32 = 1000507016;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_PROPERTIES_ARM: u32 = 1000507017;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROPERTIES_ARM: u32 = 1000507018;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_INFO_ARM: u32 = 1000507019;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_TENSOR_SEMI_STRUCTURED_SPARSITY_INFO_ARM: u32 = 1000507015;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_TOSA_PROPERTIES_ARM: u32 = 1000508000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_RENDER_AREAS_FEATURES_QCOM: u32 = 1000510000;
pub const STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_RENDER_AREAS_RENDER_PASS_BEGIN_INFO_QCOM: u32 = 1000510001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_FEATURES_KHR: u32 = 1000201000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_PROPERTIES_KHR: u32 = 1000511000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_AV1_CAPABILITIES_KHR: u32 = 1000512000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_AV1_PICTURE_INFO_KHR: u32 = 1000512001;
pub const STRUCTURE_TYPE_VIDEO_DECODE_AV1_PROFILE_INFO_KHR: u32 = 1000512003;
pub const STRUCTURE_TYPE_VIDEO_DECODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000512004;
pub const STRUCTURE_TYPE_VIDEO_DECODE_AV1_DPB_SLOT_INFO_KHR: u32 = 1000512005;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_CAPABILITIES_KHR: u32 = 1000513000;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000513001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PICTURE_INFO_KHR: u32 = 1000513002;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_DPB_SLOT_INFO_KHR: u32 = 1000513003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_AV1_FEATURES_KHR: u32 = 1000513004;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PROFILE_INFO_KHR: u32 = 1000513005;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_INFO_KHR: u32 = 1000513006;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_LAYER_INFO_KHR: u32 = 1000513007;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUALITY_LEVEL_PROPERTIES_KHR: u32 = 1000513008;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_CREATE_INFO_KHR: u32 = 1000513009;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_GOP_REMAINING_FRAME_INFO_KHR: u32 = 1000513010;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_DECODE_VP9_FEATURES_KHR: u32 = 1000514000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_VP9_CAPABILITIES_KHR: u32 = 1000514001;
pub const STRUCTURE_TYPE_VIDEO_DECODE_VP9_PICTURE_INFO_KHR: u32 = 1000514002;
pub const STRUCTURE_TYPE_VIDEO_DECODE_VP9_PROFILE_INFO_KHR: u32 = 1000514003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_1_FEATURES_KHR: u32 = 1000515000;
pub const STRUCTURE_TYPE_VIDEO_INLINE_QUERY_INFO_KHR: u32 = 1000515001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PER_STAGE_DESCRIPTOR_SET_FEATURES_NV: u32 = 1000516000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_FEATURES_QCOM: u32 = 1000518000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_PROPERTIES_QCOM: u32 = 1000518001;
pub const STRUCTURE_TYPE_SAMPLER_BLOCK_MATCH_WINDOW_CREATE_INFO_QCOM: u32 = 1000518002;
pub const STRUCTURE_TYPE_SAMPLER_CUBIC_WEIGHTS_CREATE_INFO_QCOM: u32 = 1000519000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_WEIGHTS_FEATURES_QCOM: u32 = 1000519001;
pub const STRUCTURE_TYPE_BLIT_IMAGE_CUBIC_WEIGHTS_INFO_QCOM: u32 = 1000519002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_DEGAMMA_FEATURES_QCOM: u32 = 1000520000;
pub const STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_YCBCR_DEGAMMA_CREATE_INFO_QCOM: u32 = 1000520001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_CLAMP_FEATURES_QCOM: u32 = 1000521000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_FEATURES_EXT: u32 = 1000524000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFIED_IMAGE_LAYOUTS_FEATURES_KHR: u32 = 1000527000;
pub const STRUCTURE_TYPE_ATTACHMENT_FEEDBACK_LOOP_INFO_EXT: u32 = 1000527001;
pub const STRUCTURE_TYPE_SCREEN_BUFFER_PROPERTIES_QNX: u32 = 1000529000;
pub const STRUCTURE_TYPE_SCREEN_BUFFER_FORMAT_PROPERTIES_QNX: u32 = 1000529001;
pub const STRUCTURE_TYPE_IMPORT_SCREEN_BUFFER_INFO_QNX: u32 = 1000529002;
pub const STRUCTURE_TYPE_EXTERNAL_FORMAT_QNX: u32 = 1000529003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_SCREEN_BUFFER_FEATURES_QNX: u32 = 1000529004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_DRIVER_PROPERTIES_MSFT: u32 = 1000530000;
pub const STRUCTURE_TYPE_CALIBRATED_TIMESTAMP_INFO_KHR: u32 = 1000184000;
pub const STRUCTURE_TYPE_SET_DESCRIPTOR_BUFFER_OFFSETS_INFO_EXT: u32 = 1000545007;
pub const STRUCTURE_TYPE_BIND_DESCRIPTOR_BUFFER_EMBEDDED_SAMPLERS_INFO_EXT: u32 = 1000545008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_POOL_OVERALLOCATION_FEATURES_NV: u32 = 1000546000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_FEATURES_QCOM: u32 = 1000547000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_PROPERTIES_QCOM: u32 = 1000547001;
pub const STRUCTURE_TYPE_TILE_MEMORY_REQUIREMENTS_QCOM: u32 = 1000547002;
pub const STRUCTURE_TYPE_TILE_MEMORY_BIND_INFO_QCOM: u32 = 1000547003;
pub const STRUCTURE_TYPE_TILE_MEMORY_SIZE_INFO_QCOM: u32 = 1000547004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_KHR: u32 = 1000549000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_PROPERTIES_KHR: u32 = 1000426001;
pub const STRUCTURE_TYPE_COPY_MEMORY_INDIRECT_INFO_KHR: u32 = 1000549002;
pub const STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INDIRECT_INFO_KHR: u32 = 1000549003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_FEATURES_EXT: u32 = 1000427000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_PROPERTIES_EXT: u32 = 1000427001;
pub const STRUCTURE_TYPE_DECOMPRESS_MEMORY_INFO_EXT: u32 = 1000550002;
pub const STRUCTURE_TYPE_DISPLAY_SURFACE_STEREO_CREATE_INFO_NV: u32 = 1000551000;
pub const STRUCTURE_TYPE_DISPLAY_MODE_STEREO_PROPERTIES_NV: u32 = 1000551001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_CAPABILITIES_KHR: u32 = 1000552000;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_INTRA_REFRESH_CREATE_INFO_KHR: u32 = 1000552001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_INFO_KHR: u32 = 1000552002;
pub const STRUCTURE_TYPE_VIDEO_REFERENCE_INTRA_REFRESH_INFO_KHR: u32 = 1000552003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_INTRA_REFRESH_FEATURES_KHR: u32 = 1000552004;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_CAPABILITIES_KHR: u32 = 1000553000;
pub const STRUCTURE_TYPE_VIDEO_FORMAT_QUANTIZATION_MAP_PROPERTIES_KHR: u32 = 1000553001;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_INFO_KHR: u32 = 1000553002;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_SESSION_PARAMETERS_CREATE_INFO_KHR: u32 = 1000553005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUANTIZATION_MAP_FEATURES_KHR: u32 = 1000553009;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUANTIZATION_MAP_CAPABILITIES_KHR: u32 = 1000553003;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUANTIZATION_MAP_CAPABILITIES_KHR: u32 = 1000553004;
pub const STRUCTURE_TYPE_VIDEO_FORMAT_H265_QUANTIZATION_MAP_PROPERTIES_KHR: u32 = 1000553006;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUANTIZATION_MAP_CAPABILITIES_KHR: u32 = 1000553007;
pub const STRUCTURE_TYPE_VIDEO_FORMAT_AV1_QUANTIZATION_MAP_PROPERTIES_KHR: u32 = 1000553008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAW_ACCESS_CHAINS_FEATURES_NV: u32 = 1000555000;
pub const STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DEVICE_CREATE_INFO_NV: u32 = 1000556000;
pub const STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_CREATE_INFO_NV: u32 = 1000556001;
pub const STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DATA_PARAMS_NV: u32 = 1000556002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_COMPUTE_QUEUE_PROPERTIES_NV: u32 = 1000556003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_RELAXED_EXTENDED_INSTRUCTION_FEATURES_KHR: u32 = 1000558000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COMMAND_BUFFER_INHERITANCE_FEATURES_NV: u32 = 1000559000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_FEATURES_KHR: u32 = 1000562000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_PROPERTIES_KHR: u32 = 1000562001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_LIST_KHR: u32 = 1000562002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_KHR: u32 = 1000562003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_VULKAN_PROPERTIES_KHR: u32 = 1000562004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT16_VECTOR_FEATURES_NV: u32 = 1000563000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_REPLICATED_COMPOSITES_FEATURES_EXT: u32 = 1000564000;
pub const STRUCTURE_TYPE_TENSOR_EXPLICIT_TILING_FORMAT_PROPERTIES_ARM: u32 = 1000565000;
pub const STRUCTURE_TYPE_TENSOR_ROLLING_BACKING_CREATE_INFO_ARM: u32 = 1000565001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT8_FEATURES_EXT: u32 = 1000567000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_VALIDATION_FEATURES_NV: u32 = 1000568000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_FEATURES_NV: u32 = 1000569000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_PROPERTIES_NV: u32 = 1000569001;
pub const STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_CLUSTERS_BOTTOM_LEVEL_INPUT_NV: u32 = 1000569002;
pub const STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_TRIANGLE_CLUSTER_INPUT_NV: u32 = 1000569003;
pub const STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_MOVE_OBJECTS_INPUT_NV: u32 = 1000569004;
pub const STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_INPUT_INFO_NV: u32 = 1000569005;
pub const STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_COMMANDS_INFO_NV: u32 = 1000569006;
pub const STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CLUSTER_ACCELERATION_STRUCTURE_CREATE_INFO_NV: u32 = 1000569007;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_FEATURES_NV: u32 = 1000570000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_PROPERTIES_NV: u32 = 1000570001;
pub const STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_PARTITIONED_ACCELERATION_STRUCTURE_NV: u32 = 1000570002;
pub const STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCES_INPUT_NV: u32 = 1000570003;
pub const STRUCTURE_TYPE_BUILD_PARTITIONED_ACCELERATION_STRUCTURE_INFO_NV: u32 = 1000570004;
pub const STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_FLAGS_NV: u32 = 1000570005;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_EXT: u32 = 1000572000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_EXT: u32 = 1000572001;
pub const STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_EXT: u32 = 1000572002;
pub const STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_CREATE_INFO_EXT: u32 = 1000572003;
pub const STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_EXT: u32 = 1000572004;
pub const STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_EXT: u32 = 1000572006;
pub const STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_EXT: u32 = 1000572007;
pub const STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_PIPELINE_EXT: u32 = 1000572008;
pub const STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_SHADER_EXT: u32 = 1000572009;
pub const STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_PIPELINE_INFO_EXT: u32 = 1000572010;
pub const STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_INFO_EXT: u32 = 1000572011;
pub const STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_LAYOUT_INFO_EXT: u32 = 1000572012;
pub const STRUCTURE_TYPE_GENERATED_COMMANDS_PIPELINE_INFO_EXT: u32 = 1000572013;
pub const STRUCTURE_TYPE_GENERATED_COMMANDS_SHADER_INFO_EXT: u32 = 1000572014;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_FEATURES_KHR: u32 = 1000573000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_PROPERTIES_KHR: u32 = 1000573001;
pub const STRUCTURE_TYPE_DEVICE_FAULT_INFO_KHR: u32 = 1000573002;
pub const STRUCTURE_TYPE_DEVICE_FAULT_DEBUG_INFO_KHR: u32 = 1000573003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_8_FEATURES_KHR: u32 = 1000574000;
pub const STRUCTURE_TYPE_MEMORY_BARRIER_ACCESS_FLAGS_3_KHR: u32 = 1000574002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_FEATURES_MESA: u32 = 1000575000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_PROPERTIES_MESA: u32 = 1000575001;
pub const STRUCTURE_TYPE_IMAGE_ALIGNMENT_CONTROL_CREATE_INFO_MESA: u32 = 1000575002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FMA_FEATURES_KHR: u32 = 1000579000;
pub const STRUCTURE_TYPE_PUSH_CONSTANT_BANK_INFO_NV: u32 = 1000580000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_FEATURES_NV: u32 = 1000580001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_PROPERTIES_NV: u32 = 1000580002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_EXT: u32 = 1000581000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_EXT: u32 = 1000581001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_CONTROL_FEATURES_EXT: u32 = 1000582000;
pub const STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLAMP_CONTROL_CREATE_INFO_EXT: u32 = 1000582001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_FEATURES_KHR: u32 = 1000584000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_PROPERTIES_KHR: u32 = 1000584001;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_OWNERSHIP_TRANSFER_PROPERTIES_KHR: u32 = 1000584002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_2_FEATURES_KHR: u32 = 1000586000;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H264_INLINE_SESSION_PARAMETERS_INFO_KHR: u32 = 1000586001;
pub const STRUCTURE_TYPE_VIDEO_DECODE_H265_INLINE_SESSION_PARAMETERS_INFO_KHR: u32 = 1000586002;
pub const STRUCTURE_TYPE_VIDEO_DECODE_AV1_INLINE_SESSION_PARAMETERS_INFO_KHR: u32 = 1000586003;
pub const STRUCTURE_TYPE_SURFACE_CREATE_INFO_OHOS: u32 = 1000685000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_HDR_VIVID_FEATURES_HUAWEI: u32 = 1000590000;
pub const STRUCTURE_TYPE_HDR_VIVID_DYNAMIC_METADATA_HUAWEI: u32 = 1000590001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_FEATURES_NV: u32 = 1000593000;
pub const STRUCTURE_TYPE_COOPERATIVE_MATRIX_FLEXIBLE_DIMENSIONS_PROPERTIES_NV: u32 = 1000593001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_PROPERTIES_NV: u32 = 1000593002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_OPACITY_MICROMAP_FEATURES_ARM: u32 = 1000596000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_FEEDBACK_2_FEATURES_KHR: u32 = 1000598000;
pub const STRUCTURE_TYPE_VIDEO_ENCODE_FEEDBACK_2_CAPABILITIES_KHR: u32 = 1000598001;
pub const STRUCTURE_TYPE_QUERY_POOL_VIDEO_ENCODE_PER_PARTITION_FEEDBACK_CREATE_INFO_KHR: u32 = 1000598002;
pub const STRUCTURE_TYPE_IMPORT_MEMORY_METAL_HANDLE_INFO_EXT: u32 = 1000602000;
pub const STRUCTURE_TYPE_MEMORY_METAL_HANDLE_PROPERTIES_EXT: u32 = 1000602001;
pub const STRUCTURE_TYPE_MEMORY_GET_METAL_HANDLE_INFO_EXT: u32 = 1000602002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_ZERO_ONE_FEATURES_KHR: u32 = 1000421000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_FEATURES_ARM: u32 = 1000605000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_PROPERTIES_ARM: u32 = 1000605001;
pub const STRUCTURE_TYPE_PERFORMANCE_COUNTER_ARM: u32 = 1000605002;
pub const STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_ARM: u32 = 1000605003;
pub const STRUCTURE_TYPE_RENDER_PASS_PERFORMANCE_COUNTERS_BY_REGION_BEGIN_INFO_ARM: u32 = 1000605004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INSTRUMENTATION_FEATURES_ARM: u32 = 1000607000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INSTRUMENTATION_PROPERTIES_ARM: u32 = 1000607001;
pub const STRUCTURE_TYPE_SHADER_INSTRUMENTATION_CREATE_INFO_ARM: u32 = 1000607002;
pub const STRUCTURE_TYPE_SHADER_INSTRUMENTATION_METRIC_DESCRIPTION_ARM: u32 = 1000607003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_ROBUSTNESS_FEATURES_EXT: u32 = 1000608000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FORMAT_PACK_FEATURES_ARM: u32 = 1000609000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_FEATURES_VALVE: u32 = 1000611000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_PROPERTIES_VALVE: u32 = 1000611001;
pub const STRUCTURE_TYPE_PIPELINE_FRAGMENT_DENSITY_MAP_LAYERED_CREATE_INFO_VALVE: u32 = 1000611002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_FEATURES_KHR: u32 = 1000286000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_PROPERTIES_KHR: u32 = 1000286001;
pub const STRUCTURE_TYPE_SET_PRESENT_CONFIG_NV: u32 = 1000613000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_METERING_FEATURES_NV: u32 = 1000613001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTISAMPLED_RENDER_TO_SWAPCHAIN_FEATURES_EXT: u32 = 1000616000;
pub const STRUCTURE_TYPE_SWAPCHAIN_FLAGS_SURFACE_CAPABILITIES_EXT: u32 = 1000616001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_FEATURES_EXT: u32 = 1000425000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_PROPERTIES_EXT: u32 = 1000425001;
pub const STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_OFFSET_END_INFO_EXT: u32 = 1000425002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_DEVICE_MEMORY_FEATURES_EXT: u32 = 1000620000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_MODE_FIFO_LATEST_READY_FEATURES_KHR: u32 = 1000361000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_FEATURES_KHR: u32 = 1000623000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_PROPERTIES_KHR: u32 = 1000623001;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_MICROMAP_DATA_KHR: u32 = 1000623002;
pub const STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_OPACITY_MICROMAP_KHR: u32 = 1000623003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_64_BIT_INDEXING_FEATURES_EXT: u32 = 1000627000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_RESOLVE_FEATURES_EXT: u32 = 1000628000;
pub const STRUCTURE_TYPE_BEGIN_CUSTOM_RESOLVE_INFO_EXT: u32 = 1000628001;
pub const STRUCTURE_TYPE_CUSTOM_RESOLVE_CREATE_INFO_EXT: u32 = 1000628002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_MODEL_FEATURES_QCOM: u32 = 1000629000;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_BUILTIN_MODEL_CREATE_INFO_QCOM: u32 = 1000629001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_FEATURES_KHR: u32 = 1000630000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_PROPERTIES_KHR: u32 = 1000630001;
pub const STRUCTURE_TYPE_RENDERING_ATTACHMENT_FLAGS_INFO_KHR: u32 = 1000630002;
pub const STRUCTURE_TYPE_RENDERING_END_INFO_KHR: u32 = 1000619003;
pub const STRUCTURE_TYPE_RESOLVE_IMAGE_MODE_INFO_KHR: u32 = 1000630004;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_OPTICAL_FLOW_FEATURES_ARM: u32 = 1000631000;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_OPTICAL_FLOW_PROPERTIES_ARM: u32 = 1000631001;
pub const STRUCTURE_TYPE_DATA_GRAPH_OPTICAL_FLOW_IMAGE_FORMAT_INFO_ARM: u32 = 1000631003;
pub const STRUCTURE_TYPE_DATA_GRAPH_OPTICAL_FLOW_IMAGE_FORMAT_PROPERTIES_ARM: u32 = 1000631004;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_OPTICAL_FLOW_DISPATCH_INFO_ARM: u32 = 1000631005;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_OPTICAL_FLOW_CREATE_INFO_ARM: u32 = 1000631002;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_RESOURCE_INFO_IMAGE_LAYOUT_ARM: u32 = 1000631006;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SINGLE_NODE_CREATE_INFO_ARM: u32 = 1000631007;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SINGLE_NODE_CONNECTION_ARM: u32 = 1000631008;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_FEATURES_EXT: u32 = 1000635000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_PROPERTIES_EXT: u32 = 1000635001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CACHE_INCREMENTAL_MODE_FEATURES_SEC: u32 = 1000637000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNIFORM_BUFFER_UNSIZED_ARRAY_FEATURES_EXT: u32 = 1000642000;
pub const STRUCTURE_TYPE_COMPUTE_OCCUPANCY_PRIORITY_PARAMETERS_NV: u32 = 1000645000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_OCCUPANCY_PRIORITY_FEATURES_NV: u32 = 1000645001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_LIBRARY_GROUP_HANDLES_FEATURES_KHR: u32 = 1000498000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_11_FEATURES_KHR: u32 = 1000657000;
pub const STRUCTURE_TYPE_QUEUE_FAMILY_OPTIMAL_IMAGE_TRANSFER_GRANULARITY_PROPERTIES_KHR: u32 = 1000657001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_MAINTENANCE_1_FEATURES_EXT: u32 = 1000659000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_INFO_2_EXT: u32 = 1000659001;
pub const STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_2_EXT: u32 = 1000659002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_PARTITIONED_FEATURES_EXT: u32 = 1000662000;
pub const STRUCTURE_TYPE_UBM_SURFACE_CREATE_INFO_SEC: u32 = 1000664000;
pub const STRUCTURE_TYPE_FORMAT_PROPERTIES_4_KHR: u32 = 1000668000;
pub const STRUCTURE_TYPE_IMAGE_CREATE_FLAGS_2_CREATE_INFO_KHR: u32 = 1000668001;
pub const STRUCTURE_TYPE_IMAGE_USAGE_FLAGS_2_CREATE_INFO_KHR: u32 = 1000668002;
pub const STRUCTURE_TYPE_IMAGE_VIEW_USAGE_2_CREATE_INFO_KHR: u32 = 1000668003;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_FLAGS_FEATURES_KHR: u32 = 1000668004;
pub const STRUCTURE_TYPE_IMAGE_STENCIL_USAGE_2_CREATE_INFO_KHR: u32 = 1000668005;
pub const STRUCTURE_TYPE_SHARED_PRESENT_SURFACE_CAPABILITIES_2_KHR: u32 = 1000668006;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OCP_MICROSCALING_TYPES_FEATURES_EXT: u32 = 1000672000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MIXED_FLOAT_DOT_PRODUCT_FEATURES_VALVE: u32 = 1000673000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_THROTTLE_HINT_FEATURES_SEC: u32 = 1000674000;
pub const STRUCTURE_TYPE_THROTTLE_HINT_SUBMIT_INFO_SEC: u32 = 1000674001;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_NEURAL_STATISTICS_CREATE_INFO_ARM: u32 = 1000676000;
pub const STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_NEURAL_STATISTICS_CREATE_INFO_ARM: u32 = 1000676001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_NEURAL_ACCELERATOR_STATISTICS_FEATURES_ARM: u32 = 1000676002;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVE_RESTART_INDEX_FEATURES_EXT: u32 = 1000678000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_TILING_CONTROL_FEATURES_EXT: u32 = 1000687000;
pub const STRUCTURE_TYPE_IMAGE_TILING_CONTROL_CREATE_INFO_EXT: u32 = 1000687001;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_DECODE_VECTOR_FEATURES_NV: u32 = 1000689000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIVATE_DATA_BASE_HANDLE_FEATURES_NV: u32 = 1000707000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_INFO_PROPERTIES_INTEL: u32 = 1000708000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_ALLOCATION_ALIGNMENT_FEATURES_VALVE: u32 = 1000709000;
pub const STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_ALLOCATION_ALIGNMENT_PROPERTIES_VALVE: u32 = 1000709001;
pub const STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_ALIGNMENT_ALLOCATE_INFO_VALVE: u32 = 1000709002;
pub const SUBMIT_PROTECTED_BIT: u32 = 1;
pub const SURFACE_TRANSFORM_IDENTITY_BIT_KHR: u32 = 1;
pub const SURFACE_TRANSFORM_ROTATE_90_BIT_KHR: u32 = 2;
pub const SURFACE_TRANSFORM_ROTATE_180_BIT_KHR: u32 = 4;
pub const SURFACE_TRANSFORM_ROTATE_270_BIT_KHR: u32 = 8;
pub const SURFACE_TRANSFORM_HORIZONTAL_MIRROR_BIT_KHR: u32 = 16;
pub const SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_90_BIT_KHR: u32 = 32;
pub const SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_180_BIT_KHR: u32 = 64;
pub const SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_270_BIT_KHR: u32 = 128;
pub const SURFACE_TRANSFORM_INHERIT_BIT_KHR: u32 = 256;
pub const SWAPCHAIN_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT_KHR: u32 = 1;
pub const SWAPCHAIN_CREATE_PROTECTED_BIT_KHR: u32 = 2;
pub const SWAPCHAIN_CREATE_MUTABLE_FORMAT_BIT_KHR: u32 = 4;
pub const SWAPCHAIN_CREATE_PRESENT_TIMING_BIT_EXT: u32 = 512;
pub const SWAPCHAIN_CREATE_PRESENT_ID_2_BIT_KHR: u32 = 64;
pub const SWAPCHAIN_CREATE_PRESENT_WAIT_2_BIT_KHR: u32 = 128;
pub const SWAPCHAIN_CREATE_DEFERRED_MEMORY_ALLOCATION_BIT_KHR: u32 = 8;
pub const SWAPCHAIN_CREATE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_BIT_EXT: u32 = 256;
pub const VERTEX_INPUT_RATE_VERTEX: u32 = 0;
pub const VERTEX_INPUT_RATE_INSTANCE: u32 = 1;
#[derive(Clone, Copy)]
pub struct Calls { pub destroy_instance: unsafe extern "system" fn(u64, *const AllocationCallbacks), pub enumerate_physical_devices: unsafe extern "system" fn(u64, *mut u32, *mut u64) -> i32, pub get_physical_device_properties: unsafe extern "system" fn(u64, *mut PhysicalDeviceProperties), pub get_physical_device_features: unsafe extern "system" fn(u64, *mut PhysicalDeviceFeatures), pub get_physical_device_memory_properties: unsafe extern "system" fn(u64, *mut PhysicalDeviceMemoryProperties), pub get_physical_device_memory_properties2: unsafe extern "system" fn(u64, *mut PhysicalDeviceMemoryProperties2), pub get_physical_device_queue_family_properties: unsafe extern "system" fn(u64, *mut u32, *mut QueueFamilyProperties), pub create_device: unsafe extern "system" fn(u64, *const DeviceCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub get_device_queue: unsafe extern "system" fn(u64, u32, u32, *mut u64), pub allocate_memory: unsafe extern "system" fn(u64, *const MemoryAllocateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub free_memory: unsafe extern "system" fn(u64, u64, *const AllocationCallbacks), pub map_memory: unsafe extern "system" fn(u64, u64, u64, u64, u32, *mut u8) -> i32, pub create_buffer: unsafe extern "system" fn(u64, *const BufferCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub destroy_buffer: unsafe extern "system" fn(u64, u64, *const AllocationCallbacks), pub get_buffer_memory_requirements: unsafe extern "system" fn(u64, u64, *mut MemoryRequirements), pub bind_buffer_memory: unsafe extern "system" fn(u64, u64, u64, u64) -> i32, pub get_buffer_device_address: unsafe extern "system" fn(u64, *const BufferDeviceAddressInfo) -> u64, pub create_image: unsafe extern "system" fn(u64, *const ImageCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub destroy_image: unsafe extern "system" fn(u64, u64, *const AllocationCallbacks), pub get_image_memory_requirements: unsafe extern "system" fn(u64, u64, *mut MemoryRequirements), pub bind_image_memory: unsafe extern "system" fn(u64, u64, u64, u64) -> i32, pub create_image_view: unsafe extern "system" fn(u64, *const ImageViewCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub destroy_image_view: unsafe extern "system" fn(u64, u64, *const AllocationCallbacks), pub create_sampler: unsafe extern "system" fn(u64, *const SamplerCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub create_descriptor_set_layout: unsafe extern "system" fn(u64, *const DescriptorSetLayoutCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub create_descriptor_pool: unsafe extern "system" fn(u64, *const DescriptorPoolCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub allocate_descriptor_sets: unsafe extern "system" fn(u64, *const DescriptorSetAllocateInfo, *mut u64) -> i32, pub update_descriptor_sets: unsafe extern "system" fn(u64, u32, *const WriteDescriptorSet, u32, *const CopyDescriptorSet), pub create_pipeline_layout: unsafe extern "system" fn(u64, *const PipelineLayoutCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub create_shader_module: unsafe extern "system" fn(u64, *const ShaderModuleCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub destroy_shader_module: unsafe extern "system" fn(u64, u64, *const AllocationCallbacks), pub create_graphics_pipelines: unsafe extern "system" fn(u64, u64, u32, *const GraphicsPipelineCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub create_compute_pipelines: unsafe extern "system" fn(u64, u64, u32, *const ComputePipelineCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub create_pipeline_cache: unsafe extern "system" fn(u64, *const PipelineCacheCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub get_pipeline_cache_data: unsafe extern "system" fn(u64, u64, *mut usize, *mut u8) -> i32, pub create_command_pool: unsafe extern "system" fn(u64, *const CommandPoolCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub allocate_command_buffers: unsafe extern "system" fn(u64, *const CommandBufferAllocateInfo, *mut u64) -> i32, pub begin_command_buffer: unsafe extern "system" fn(u64, *const CommandBufferBeginInfo) -> i32, pub end_command_buffer: unsafe extern "system" fn(u64) -> i32, pub reset_command_buffer: unsafe extern "system" fn(u64, u32) -> i32, pub create_query_pool: unsafe extern "system" fn(u64, *const QueryPoolCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub reset_query_pool: unsafe extern "system" fn(u64, u64, u32, u32), pub get_query_pool_results: unsafe extern "system" fn(u64, u64, u32, u32, usize, *mut u8, u64, u32) -> i32, pub cmd_write_timestamp2: unsafe extern "system" fn(u64, u64, u64, u32), pub queue_submit2: unsafe extern "system" fn(u64, u32, *const SubmitInfo2, u64) -> i32, pub queue_bind_sparse: unsafe extern "system" fn(u64, u32, *const BindSparseInfo, u64) -> i32, pub queue_wait_idle: unsafe extern "system" fn(u64) -> i32, pub device_wait_idle: unsafe extern "system" fn(u64) -> i32, pub create_fence: unsafe extern "system" fn(u64, *const FenceCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub wait_for_fences: unsafe extern "system" fn(u64, u32, *const u64, u32, u64) -> i32, pub reset_fences: unsafe extern "system" fn(u64, u32, *const u64) -> i32, pub create_semaphore: unsafe extern "system" fn(u64, *const SemaphoreCreateInfo, *const AllocationCallbacks, *mut u64) -> i32, pub cmd_bind_pipeline: unsafe extern "system" fn(u64, u32, u64), pub cmd_bind_descriptor_sets: unsafe extern "system" fn(u64, u32, u64, u32, u32, *const u64, u32, *const u32), pub cmd_push_constants: unsafe extern "system" fn(u64, u64, u32, u32, u32, *const u8), pub cmd_bind_index_buffer: unsafe extern "system" fn(u64, u64, u64, u32), pub cmd_draw: unsafe extern "system" fn(u64, u32, u32, u32, u32), pub cmd_draw_indirect: unsafe extern "system" fn(u64, u64, u64, u32, u32), pub cmd_draw_indexed: unsafe extern "system" fn(u64, u32, u32, u32, i32, u32), pub cmd_dispatch: unsafe extern "system" fn(u64, u32, u32, u32), pub cmd_dispatch_indirect: unsafe extern "system" fn(u64, u64, u64), pub cmd_begin_rendering: unsafe extern "system" fn(u64, *const RenderingInfo), pub cmd_end_rendering: unsafe extern "system" fn(u64), pub cmd_pipeline_barrier2: unsafe extern "system" fn(u64, *const DependencyInfo), pub cmd_copy_buffer: unsafe extern "system" fn(u64, u64, u64, u32, *const BufferCopy), pub cmd_fill_buffer: unsafe extern "system" fn(u64, u64, u64, u64, u32), pub cmd_update_buffer: unsafe extern "system" fn(u64, u64, u64, u64, *const u8), pub cmd_copy_image: unsafe extern "system" fn(u64, u64, u32, u64, u32, u32, *const ImageCopy), pub cmd_copy_buffer_to_image: unsafe extern "system" fn(u64, u64, u64, u32, u32, *const BufferImageCopy), pub cmd_copy_image_to_buffer: unsafe extern "system" fn(u64, u64, u32, u64, u32, *const BufferImageCopy), pub cmd_blit_image: unsafe extern "system" fn(u64, u64, u32, u64, u32, u32, *const ImageBlit, u32), pub cmd_clear_color_image: unsafe extern "system" fn(u64, u64, u32, *const ClearColorValue, u32, *const ImageSubresourceRange), pub cmd_clear_depth_stencil_image: unsafe extern "system" fn(u64, u64, u32, *const ClearDepthStencilValue, u32, *const ImageSubresourceRange), pub cmd_set_viewport: unsafe extern "system" fn(u64, u32, u32, *const Viewport), pub cmd_set_scissor: unsafe extern "system" fn(u64, u32, u32, *const Rect2D), pub cmd_set_depth_bounds: unsafe extern "system" fn(u64, f32, f32), pub cmd_set_depth_bounds_test_enable: unsafe extern "system" fn(u64, u32), pub cmd_set_blend_constants: unsafe extern "system" fn(u64, *const f32), pub cmd_set_stencil_reference: unsafe extern "system" fn(u64, u32, u32), pub cmd_set_stencil_compare_mask: unsafe extern "system" fn(u64, u32, u32), pub cmd_set_stencil_write_mask: unsafe extern "system" fn(u64, u32, u32), pub cmd_set_depth_bias: unsafe extern "system" fn(u64, f32, f32, f32), pub get_memory_host_pointer_properties_ext: unsafe extern "system" fn(u64, u32, *const u8, *mut MemoryHostPointerPropertiesEXT) -> i32, pub create_win32_surface_khr: unsafe extern "system" fn(u64, *const Win32SurfaceCreateInfoKHR, *const AllocationCallbacks, *mut u64) -> i32, pub get_physical_device_surface_capabilities_khr: unsafe extern "system" fn(u64, u64, *mut SurfaceCapabilitiesKHR) -> i32, pub get_physical_device_surface_formats_khr: unsafe extern "system" fn(u64, u64, *mut u32, *mut SurfaceFormatKHR) -> i32, pub get_physical_device_surface_support_khr: unsafe extern "system" fn(u64, u32, u64, *mut u32) -> i32, pub get_physical_device_surface_present_modes_khr: unsafe extern "system" fn(u64, u64, *mut u32, *mut u32) -> i32, pub create_swapchain_khr: unsafe extern "system" fn(u64, *const SwapchainCreateInfoKHR, *const AllocationCallbacks, *mut u64) -> i32, pub destroy_swapchain_khr: unsafe extern "system" fn(u64, u64, *const AllocationCallbacks), pub get_swapchain_images_khr: unsafe extern "system" fn(u64, u64, *mut u32, *mut u64) -> i32, pub acquire_next_image_khr: unsafe extern "system" fn(u64, u64, u64, u64, u64, *mut u32) -> i32, pub queue_present_khr: unsafe extern "system" fn(u64, *const PresentInfoKHR) -> i32, pub create_acceleration_structure_khr: unsafe extern "system" fn(u64, *const AccelerationStructureCreateInfoKHR, *const AllocationCallbacks, *mut u64) -> i32, pub destroy_acceleration_structure_khr: unsafe extern "system" fn(u64, u64, *const AllocationCallbacks), pub get_acceleration_structure_build_sizes_khr: unsafe extern "system" fn(u64, u32, *const AccelerationStructureBuildGeometryInfoKHR, *const u32, *mut AccelerationStructureBuildSizesInfoKHR), pub cmd_build_acceleration_structures_khr: unsafe extern "system" fn(u64, u32, *const AccelerationStructureBuildGeometryInfoKHR, *const AccelerationStructureBuildRangeInfoKHR), pub get_acceleration_structure_device_address_khr: unsafe extern "system" fn(u64, *const AccelerationStructureDeviceAddressInfoKHR) -> u64 }
impl Calls {
    /// `find` gives a function's address by its name, 0 when it is not there.
    pub unsafe fn new(find: impl Fn(&std::ffi::CStr) -> u64) -> Result<Calls, String> {
        let get = |n: &std::ffi::CStr| match find(n) { 0 => Err(format!("Vulkan has no {n:?}")), a => Ok(a) };
        Ok(Calls { destroy_instance: std::mem::transmute(get(c"vkDestroyInstance")?), enumerate_physical_devices: std::mem::transmute(get(c"vkEnumeratePhysicalDevices")?), get_physical_device_properties: std::mem::transmute(get(c"vkGetPhysicalDeviceProperties")?), get_physical_device_features: std::mem::transmute(get(c"vkGetPhysicalDeviceFeatures")?), get_physical_device_memory_properties: std::mem::transmute(get(c"vkGetPhysicalDeviceMemoryProperties")?), get_physical_device_memory_properties2: std::mem::transmute(get(c"vkGetPhysicalDeviceMemoryProperties2")?), get_physical_device_queue_family_properties: std::mem::transmute(get(c"vkGetPhysicalDeviceQueueFamilyProperties")?), create_device: std::mem::transmute(get(c"vkCreateDevice")?), get_device_queue: std::mem::transmute(get(c"vkGetDeviceQueue")?), allocate_memory: std::mem::transmute(get(c"vkAllocateMemory")?), free_memory: std::mem::transmute(get(c"vkFreeMemory")?), map_memory: std::mem::transmute(get(c"vkMapMemory")?), create_buffer: std::mem::transmute(get(c"vkCreateBuffer")?), destroy_buffer: std::mem::transmute(get(c"vkDestroyBuffer")?), get_buffer_memory_requirements: std::mem::transmute(get(c"vkGetBufferMemoryRequirements")?), bind_buffer_memory: std::mem::transmute(get(c"vkBindBufferMemory")?), get_buffer_device_address: std::mem::transmute(get(c"vkGetBufferDeviceAddress")?), create_image: std::mem::transmute(get(c"vkCreateImage")?), destroy_image: std::mem::transmute(get(c"vkDestroyImage")?), get_image_memory_requirements: std::mem::transmute(get(c"vkGetImageMemoryRequirements")?), bind_image_memory: std::mem::transmute(get(c"vkBindImageMemory")?), create_image_view: std::mem::transmute(get(c"vkCreateImageView")?), destroy_image_view: std::mem::transmute(get(c"vkDestroyImageView")?), create_sampler: std::mem::transmute(get(c"vkCreateSampler")?), create_descriptor_set_layout: std::mem::transmute(get(c"vkCreateDescriptorSetLayout")?), create_descriptor_pool: std::mem::transmute(get(c"vkCreateDescriptorPool")?), allocate_descriptor_sets: std::mem::transmute(get(c"vkAllocateDescriptorSets")?), update_descriptor_sets: std::mem::transmute(get(c"vkUpdateDescriptorSets")?), create_pipeline_layout: std::mem::transmute(get(c"vkCreatePipelineLayout")?), create_shader_module: std::mem::transmute(get(c"vkCreateShaderModule")?), destroy_shader_module: std::mem::transmute(get(c"vkDestroyShaderModule")?), create_graphics_pipelines: std::mem::transmute(get(c"vkCreateGraphicsPipelines")?), create_compute_pipelines: std::mem::transmute(get(c"vkCreateComputePipelines")?), create_pipeline_cache: std::mem::transmute(get(c"vkCreatePipelineCache")?), get_pipeline_cache_data: std::mem::transmute(get(c"vkGetPipelineCacheData")?), create_command_pool: std::mem::transmute(get(c"vkCreateCommandPool")?), allocate_command_buffers: std::mem::transmute(get(c"vkAllocateCommandBuffers")?), begin_command_buffer: std::mem::transmute(get(c"vkBeginCommandBuffer")?), end_command_buffer: std::mem::transmute(get(c"vkEndCommandBuffer")?), reset_command_buffer: std::mem::transmute(get(c"vkResetCommandBuffer")?), create_query_pool: std::mem::transmute(get(c"vkCreateQueryPool")?), reset_query_pool: std::mem::transmute(get(c"vkResetQueryPool")?), get_query_pool_results: std::mem::transmute(get(c"vkGetQueryPoolResults")?), cmd_write_timestamp2: std::mem::transmute(get(c"vkCmdWriteTimestamp2")?), queue_submit2: std::mem::transmute(get(c"vkQueueSubmit2")?), queue_bind_sparse: std::mem::transmute(get(c"vkQueueBindSparse")?), queue_wait_idle: std::mem::transmute(get(c"vkQueueWaitIdle")?), device_wait_idle: std::mem::transmute(get(c"vkDeviceWaitIdle")?), create_fence: std::mem::transmute(get(c"vkCreateFence")?), wait_for_fences: std::mem::transmute(get(c"vkWaitForFences")?), reset_fences: std::mem::transmute(get(c"vkResetFences")?), create_semaphore: std::mem::transmute(get(c"vkCreateSemaphore")?), cmd_bind_pipeline: std::mem::transmute(get(c"vkCmdBindPipeline")?), cmd_bind_descriptor_sets: std::mem::transmute(get(c"vkCmdBindDescriptorSets")?), cmd_push_constants: std::mem::transmute(get(c"vkCmdPushConstants")?), cmd_bind_index_buffer: std::mem::transmute(get(c"vkCmdBindIndexBuffer")?), cmd_draw: std::mem::transmute(get(c"vkCmdDraw")?), cmd_draw_indirect: std::mem::transmute(get(c"vkCmdDrawIndirect")?), cmd_draw_indexed: std::mem::transmute(get(c"vkCmdDrawIndexed")?), cmd_dispatch: std::mem::transmute(get(c"vkCmdDispatch")?), cmd_dispatch_indirect: std::mem::transmute(get(c"vkCmdDispatchIndirect")?), cmd_begin_rendering: std::mem::transmute(get(c"vkCmdBeginRendering")?), cmd_end_rendering: std::mem::transmute(get(c"vkCmdEndRendering")?), cmd_pipeline_barrier2: std::mem::transmute(get(c"vkCmdPipelineBarrier2")?), cmd_copy_buffer: std::mem::transmute(get(c"vkCmdCopyBuffer")?), cmd_fill_buffer: std::mem::transmute(get(c"vkCmdFillBuffer")?), cmd_update_buffer: std::mem::transmute(get(c"vkCmdUpdateBuffer")?), cmd_copy_image: std::mem::transmute(get(c"vkCmdCopyImage")?), cmd_copy_buffer_to_image: std::mem::transmute(get(c"vkCmdCopyBufferToImage")?), cmd_copy_image_to_buffer: std::mem::transmute(get(c"vkCmdCopyImageToBuffer")?), cmd_blit_image: std::mem::transmute(get(c"vkCmdBlitImage")?), cmd_clear_color_image: std::mem::transmute(get(c"vkCmdClearColorImage")?), cmd_clear_depth_stencil_image: std::mem::transmute(get(c"vkCmdClearDepthStencilImage")?), cmd_set_viewport: std::mem::transmute(get(c"vkCmdSetViewport")?), cmd_set_scissor: std::mem::transmute(get(c"vkCmdSetScissor")?), cmd_set_depth_bounds: std::mem::transmute(get(c"vkCmdSetDepthBounds")?), cmd_set_depth_bounds_test_enable: std::mem::transmute(get(c"vkCmdSetDepthBoundsTestEnable")?), cmd_set_blend_constants: std::mem::transmute(get(c"vkCmdSetBlendConstants")?), cmd_set_stencil_reference: std::mem::transmute(get(c"vkCmdSetStencilReference")?), cmd_set_stencil_compare_mask: std::mem::transmute(get(c"vkCmdSetStencilCompareMask")?), cmd_set_stencil_write_mask: std::mem::transmute(get(c"vkCmdSetStencilWriteMask")?), cmd_set_depth_bias: std::mem::transmute(get(c"vkCmdSetDepthBias")?), get_memory_host_pointer_properties_ext: std::mem::transmute(get(c"vkGetMemoryHostPointerPropertiesEXT")?), create_win32_surface_khr: std::mem::transmute(get(c"vkCreateWin32SurfaceKHR")?), get_physical_device_surface_capabilities_khr: std::mem::transmute(get(c"vkGetPhysicalDeviceSurfaceCapabilitiesKHR")?), get_physical_device_surface_formats_khr: std::mem::transmute(get(c"vkGetPhysicalDeviceSurfaceFormatsKHR")?), get_physical_device_surface_support_khr: std::mem::transmute(get(c"vkGetPhysicalDeviceSurfaceSupportKHR")?), get_physical_device_surface_present_modes_khr: std::mem::transmute(get(c"vkGetPhysicalDeviceSurfacePresentModesKHR")?), create_swapchain_khr: std::mem::transmute(get(c"vkCreateSwapchainKHR")?), destroy_swapchain_khr: std::mem::transmute(get(c"vkDestroySwapchainKHR")?), get_swapchain_images_khr: std::mem::transmute(get(c"vkGetSwapchainImagesKHR")?), acquire_next_image_khr: std::mem::transmute(get(c"vkAcquireNextImageKHR")?), queue_present_khr: std::mem::transmute(get(c"vkQueuePresentKHR")?), create_acceleration_structure_khr: std::mem::transmute(get(c"vkCreateAccelerationStructureKHR")?), destroy_acceleration_structure_khr: std::mem::transmute(get(c"vkDestroyAccelerationStructureKHR")?), get_acceleration_structure_build_sizes_khr: std::mem::transmute(get(c"vkGetAccelerationStructureBuildSizesKHR")?), cmd_build_acceleration_structures_khr: std::mem::transmute(get(c"vkCmdBuildAccelerationStructuresKHR")?), get_acceleration_structure_device_address_khr: std::mem::transmute(get(c"vkGetAccelerationStructureDeviceAddressKHR")?) })
    }
}
