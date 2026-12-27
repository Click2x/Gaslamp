# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes src/vk.rs and src/ops.rs: only what we use of Vulkan and SPIR-V, out of the official lists of the Vulkan SDK.
python tools/bind.py C:/VulkanSDK/VERSION"""
import json, re, sys, xml.etree.ElementTree as X
SDK = sys.argv[1]
GLOBAL = 'vkCreateInstance'.split()
COMMANDS = '''vkDestroyInstance vkEnumeratePhysicalDevices vkGetPhysicalDeviceProperties vkGetPhysicalDeviceFeatures vkGetPhysicalDeviceMemoryProperties vkGetPhysicalDeviceMemoryProperties2 vkGetPhysicalDeviceQueueFamilyProperties vkCreateDevice vkGetDeviceQueue
vkAllocateMemory vkFreeMemory vkMapMemory vkCreateBuffer vkDestroyBuffer vkGetBufferMemoryRequirements vkBindBufferMemory vkGetBufferDeviceAddress
vkCreateImage vkDestroyImage vkGetImageMemoryRequirements vkBindImageMemory vkCreateImageView vkDestroyImageView vkCreateSampler
vkCreateDescriptorSetLayout vkCreateDescriptorPool vkAllocateDescriptorSets vkUpdateDescriptorSets vkCreatePipelineLayout vkCreateShaderModule vkDestroyShaderModule
vkCreateGraphicsPipelines vkCreateComputePipelines vkCreatePipelineCache vkGetPipelineCacheData vkCreateCommandPool vkAllocateCommandBuffers vkBeginCommandBuffer vkEndCommandBuffer vkResetCommandBuffer
vkCreateQueryPool vkResetQueryPool vkGetQueryPoolResults vkCmdWriteTimestamp2
vkQueueSubmit2 vkQueueBindSparse vkQueueWaitIdle vkDeviceWaitIdle vkCreateFence vkWaitForFences vkResetFences vkCreateSemaphore
vkCmdBindPipeline vkCmdBindDescriptorSets vkCmdPushConstants vkCmdBindIndexBuffer vkCmdDraw vkCmdDrawIndirect vkCmdDrawIndexed vkCmdDispatch vkCmdDispatchIndirect vkCmdBeginRendering vkCmdEndRendering vkCmdPipelineBarrier2
vkCmdCopyBuffer vkCmdFillBuffer vkCmdUpdateBuffer vkCmdCopyImage vkCmdCopyBufferToImage vkCmdCopyImageToBuffer vkCmdBlitImage vkCmdClearColorImage vkCmdClearDepthStencilImage vkCmdSetViewport vkCmdSetScissor vkCmdSetDepthBounds vkCmdSetDepthBoundsTestEnable vkCmdSetBlendConstants vkCmdSetStencilReference vkCmdSetStencilCompareMask vkCmdSetStencilWriteMask vkCmdSetDepthBias
vkGetMemoryHostPointerPropertiesEXT vkCreateWin32SurfaceKHR vkGetPhysicalDeviceSurfaceCapabilitiesKHR vkGetPhysicalDeviceSurfaceFormatsKHR vkGetPhysicalDeviceSurfaceSupportKHR vkGetPhysicalDeviceSurfacePresentModesKHR
vkCreateSwapchainKHR vkDestroySwapchainKHR vkGetSwapchainImagesKHR vkAcquireNextImageKHR vkQueuePresentKHR
vkCreateAccelerationStructureKHR vkDestroyAccelerationStructureKHR vkGetAccelerationStructureBuildSizesKHR vkCmdBuildAccelerationStructuresKHR vkGetAccelerationStructureDeviceAddressKHR'''.split()
MORE = '''VkPhysicalDeviceAccelerationStructureFeaturesKHR VkPhysicalDeviceRayQueryFeaturesKHR VkAccelerationStructureGeometryKHR VkAccelerationStructureBuildRangeInfoKHR VkPhysicalDeviceFeatures2 VkPhysicalDeviceVulkan11Features VkPhysicalDeviceVulkan12Features VkPhysicalDeviceVulkan13Features VkImportMemoryHostPointerInfoEXT VkMemoryAllocateFlagsInfo VkExternalMemoryBufferCreateInfo
VkPipelineRenderingCreateInfo VkBufferMemoryBarrier2 VkMemoryBarrier2 VkDescriptorSetLayoutBindingFlagsCreateInfo VkSamplerCustomBorderColorCreateInfoEXT VkPhysicalDeviceCustomBorderColorFeaturesEXT VkPhysicalDeviceMemoryBudgetPropertiesEXT VkSemaphoreTypeCreateInfo VkTimelineSemaphoreSubmitInfo VkImageFormatListCreateInfo VkImageViewUsageCreateInfo'''.split()
PLAIN = {'void': 'u8', 'char': 'u8', 'float': 'f32', 'double': 'f64', 'uint8_t': 'u8', 'uint16_t': 'u16', 'uint32_t': 'u32', 'uint64_t': 'u64', 'int32_t': 'i32', 'int64_t': 'i64', 'size_t': 'usize', 'int': 'i32', 'HWND': 'u64', 'HINSTANCE': 'u64'}
WORDS = {'type', 'ref', 'match', 'mod', 'move', 'use', 'where', 'loop', 'in', 'fn'}
r = X.parse(f'{SDK}/share/vulkan/registry/vk.xml').getroot()
def vulkan(e): return 'vulkan' in e.get('api', 'vulkan').split(',')
types = {}
for t in r.find('types'):
    if vulkan(t): types[t.get('name') or t.findtext('name')] = t
consts = {e.get('name'): e.get('value') for g in r.findall('enums') if g.get('name') == 'API Constants' for e in g}
values = {}  # enum type -> {name: number}
for g in r.findall('enums'):
    d = values.setdefault(g.get('name'), {})
    for e in g.findall('enum'):
        if e.get('value') and g.get('name') != 'API Constants': d[e.get('name')] = int(e.get('value'), 0)
        elif e.get('bitpos'): d[e.get('name')] = 1 << int(e.get('bitpos'))
def extend(where, number):
    if not vulkan(where): return
    for e in where.iter('enum'):
        if not e.get('extends') or not vulkan(e): continue
        d = values.setdefault(e.get('extends'), {}); n = e.get('name')
        if e.get('bitpos'): d[n] = 1 << int(e.get('bitpos'))
        elif e.get('value'): d[n] = int(e.get('value'), 0)
        elif e.get('offset'): d[n] = (1000000000 + (int(e.get('extnumber') or number) - 1) * 1000 + int(e.get('offset'))) * (-1 if e.get('dir') else 1)
for f in r.findall('feature'): extend(f, 0)
for f in r.find('extensions'):
    if 'vulkan' in (f.get('supported') or '').split(','): extend(f, f.get('number'))
out, seen, enums = [], set(), set()
def text(e): return (e.text or '') + ''.join(text(c) + (c.tail or '') if c.tag != 'comment' else c.tail or '' for c in e)
def snake(n): n = re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '_', n).lower(); return n + '_' if n in WORDS else n
def kind(name):
    """The Rust name of a type; writes the type itself when it is new."""
    if name in PLAIN: return PLAIN[name]
    t = types.get(name)
    if t is None: return 'u64'
    if t.get('alias'): return kind(t.get('alias'))
    c = t.get('category')
    if c == 'enum': enums.add(name); return 'i32' if name == 'VkResult' else 'u32'
    if c == 'bitmask':
        bits = t.get('requires') or t.get('bitvalues')
        if bits: enums.add(bits)
        return 'u64' if 'VkFlags64' in text(t) else 'u32'
    if c == 'handle' or c == 'funcpointer': return 'u64'
    if c == 'basetype': return {'VkBool32': 'u32', 'VkDeviceSize': 'u64', 'VkDeviceAddress': 'u64', 'VkSampleMask': 'u32', 'VkFlags': 'u32', 'VkFlags64': 'u64'}.get(name, 'u64')
    if c in ('struct', 'union'):
        if name not in seen: seen.add(name); struct(name, t)
        return name[2:]
    return 'u64'
def member(m):
    base = kind(m.findtext('type')); s = text(m); stars = s.count('*')
    ty = 'u64' if stars else base
    for n in reversed(re.findall(r'\[(\w+)\]', s)): ty = f'[{ty}; {consts.get(n, n)}]'
    return snake(m.findtext('name')), ty
def struct(name, t):
    f = [(m, *member(m)) for m in t.findall('member') if vulkan(m)]
    st = next((m.get('values') for m, *_ in f if m.findtext('name') == 'sType' and m.get('values')), None)
    u = t.get('category') == 'union'
    bits = [m for m, *_ in f if re.search(r':\s*\d+', text(m))]
    assert not bits, name
    body = ', '.join(f'pub {n}: {ty}' for _, n, ty in f)
    out.append(f'#[repr(C)]\n#[derive(Clone, Copy)]\npub {"union" if u else "struct"} {name[2:]} {{ {body} }}')
    new = f'let mut s: Self = unsafe {{ std::mem::zeroed() }}; s.s_type = {values["VkStructureType"][st]}; s' if st else 'unsafe { std::mem::zeroed() }'
    out.append(f'impl Default for {name[2:]} {{ fn default() -> Self {{ {new} }} }}')
cmds = {}
for c in r.find('commands'):
    if c.get('alias'): continue
    if vulkan(c): cmds[c.find('proto').findtext('name')] = c
def signature(c):
    p = []
    for m in cmds[c].findall('param'):
        if not vulkan(m): continue
        base = kind(m.findtext('type')); s = text(m)
        n = snake(m.findtext('name'))
        if '[' in s: ty = f'*const {base}'
        elif '*' in s: ty = ('*const ' if 'const' in s else '*mut ') + base
        else: ty = base
        p.append((n, ty))
    ret = cmds[c].find('proto').findtext('type')
    return p, '' if ret == 'void' else ' -> ' + kind(ret)
sig = {c: signature(c) for c in GLOBAL + COMMANDS}
for m in MORE: kind(m)
o = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! Written by tools/bind.py out of the Vulkan SDK\'s vk.xml (Khronos, Apache-2.0 or MIT). Pointers inside structures are plain numbers.', '#![allow(dead_code, clippy::all)]', '']
o += out
for e in sorted(enums):
    for n, v in values.get(e, {}).items():
        ty = 'i32' if e == 'VkResult' else 'u64' if v >= 1 << 32 or e.endswith('Flag2Bits') or e.endswith('FlagBits2') else 'u32'
        o.append(f'pub const {n[3:]}: {ty} = {v};') if v >= 0 or ty == 'i32' else None
o.append('#[derive(Clone, Copy)]\npub struct Calls { ' + ', '.join(f'pub {snake(c[2:])}: unsafe extern "system" fn({", ".join(t for _, t in sig[c][0])}){sig[c][1]}' for c in COMMANDS) + ' }')
o.append('impl Calls {\n    /// `find` gives a function\'s address by its name, 0 when it is not there.\n    pub unsafe fn new(find: impl Fn(&std::ffi::CStr) -> u64) -> Result<Calls, String> {\n        let get = |n: &std::ffi::CStr| match find(n) { 0 => Err(format!("Vulkan has no {n:?}")), a => Ok(a) };\n        Ok(Calls { ' + ', '.join(f'{snake(c[2:])}: std::mem::transmute(get(c"{c}")?)' for c in COMMANDS) + ' })\n    }\n}')
open('src/vk.rs', 'w', newline='\n').write('\n'.join(o) + '\n')

g = json.load(open(f'{SDK}/Include/spirv/unified1/spirv.core.grammar.json'))
OPS = '''Extension ExtInstImport MemoryModel EntryPoint ExecutionMode Capability TypeVoid TypeBool TypeInt TypeFloat TypeVector TypeImage TypeSampler TypeSampledImage TypeArray TypeRuntimeArray TypeStruct TypePointer TypeFunction
TypeForwardPointer ConstantTrue ConstantFalse Constant ConstantComposite ConstantNull Function FunctionParameter FunctionEnd FunctionCall Variable Load Store AccessChain Decorate MemberDecorate CompositeConstruct CompositeExtract
SampledImage ImageSampleImplicitLod ImageSampleExplicitLod ImageSampleDrefImplicitLod ImageSampleDrefExplicitLod ImageFetch ImageGather ImageDrefGather ImageRead ImageWrite ImageQuerySizeLod ImageQueryLod ImageQueryLevels ConvertFToU ConvertFToS ConvertSToF ConvertUToF
FConvert ConvertUToPtr Bitcast SNegate FNegate IAdd FAdd ISub FSub IMul FMul UDiv FDiv IAddCarry ISubBorrow UMulExtended SMulExtended LogicalOr LogicalAnd LogicalNot LogicalNotEqual LogicalEqual Select IEqual INotEqual UGreaterThan SGreaterThan UGreaterThanEqual SGreaterThanEqual
VectorTimesScalar ULessThan SLessThan ULessThanEqual SLessThanEqual FOrdEqual FOrdNotEqual FOrdLessThan FOrdGreaterThan FOrdLessThanEqual FOrdGreaterThanEqual FUnordEqual FUnordNotEqual FUnordLessThan FUnordGreaterThan FUnordLessThanEqual FUnordGreaterThanEqual
IsNan IsInf ShiftRightLogical ShiftRightArithmetic ShiftLeftLogical BitwiseOr BitwiseXor BitwiseAnd Not BitFieldInsert BitFieldSExtract BitFieldUExtract BitReverse BitCount DPdx DPdy ControlBarrier MemoryBarrier
AtomicLoad AtomicStore AtomicExchange AtomicCompareExchange AtomicIIncrement AtomicIDecrement AtomicIAdd AtomicISub AtomicSMin AtomicUMin AtomicSMax AtomicUMax AtomicAnd AtomicOr AtomicXor LoopMerge SelectionMerge Label Branch BranchConditional Switch Kill Return ReturnValue Unreachable
DemoteToHelperInvocation Undef VectorShuffle CopyObject Any All Dot FMod FRem UMod UConvert SConvert GroupNonUniformBroadcastFirst GroupNonUniformQuadBroadcast EmitVertex EndPrimitive ImageTexelPointer CompositeInsert TypeAccelerationStructureKHR TypeRayQueryKHR RayQueryInitializeKHR RayQueryProceedKHR RayQueryGetIntersectionTypeKHR RayQueryGetIntersectionTKHR ConvertUToAccelerationStructureKHR'''.split()
byname = {i['opname']: i['opcode'] for i in g['instructions']}
for i in g['instructions']:
    for a in i.get('aliases', []): byname[a] = i['opcode']
o = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! Written by tools/bind.py out of the SPIR-V grammar in the Vulkan SDK (Khronos, MIT).', '#![allow(dead_code, non_upper_case_globals)]']
o += [f'pub const {n}: u32 = {byname["Op" + n]};' for n in OPS]
KINDS = {'Capability': 'Shader RayQueryKHR Sampled1D Image1D ImageBuffer SampledCubeArray ImageCubeArray ImageGatherExtended StorageImageWriteWithoutFormat StorageImageReadWithoutFormat PhysicalStorageBufferAddresses RuntimeDescriptorArray ShaderNonUniform SampledImageArrayNonUniformIndexing StorageImageArrayNonUniformIndexing StorageBufferArrayNonUniformIndexing Int64 Geometry ClipDistance CullDistance DemoteToHelperInvocation DerivativeControl ImageQuery DrawParameters FragmentBarycentricKHR Int8 Int16 StorageBuffer8BitAccess StorageBuffer16BitAccess GroupNonUniform GroupNonUniformBallot GroupNonUniformQuad Tessellation MinLod',
    'Decoration': 'Block ArrayStride MatrixStride BuiltIn NoPerspective Flat Location Binding DescriptorSet Offset NonUniform Aliased Restrict Coherent Volatile NonWritable NonReadable NoContraction Centroid Sample AliasedPointer Invariant',
    'BuiltIn': 'Position PointSize ClipDistance VertexId InstanceId FragCoord FrontFacing FragDepth GlobalInvocationId LocalInvocationId WorkgroupId VertexIndex InstanceIndex LocalInvocationIndex Layer ViewportIndex SampleId SampleMask PrimitiveId InvocationId',
    'StorageClass': 'UniformConstant Input Uniform Output Workgroup Private Function PushConstant Image StorageBuffer PhysicalStorageBuffer',
    'ExecutionModel': 'Vertex Fragment GLCompute Geometry', 'ExecutionMode': 'OriginUpperLeft LocalSize DepthReplacing EarlyFragmentTests Triangles OutputTriangleStrip OutputVertices Invocations SignedZeroInfNanPreserve DenormPreserve'}
for k, names in KINDS.items():
    d = {}
    for e in next(x for x in g['operand_kinds'] if x['kind'] == k)['enumerants']:
        for n in [e['enumerant']] + e.get('aliases', []): d[n] = e['value']
    o += [f'pub const {k}{n}: u32 = {d[n]};' for n in names.split()]
g = json.load(open(f'{SDK}/Include/spirv/unified1/extinst.glsl.std.450.grammar.json'))
o += [f'pub const G{i["opname"]}: u32 = {i["opcode"]};' for i in g['instructions']]
open('src/ops.rs', 'w', newline='\n').write('\n'.join(o) + '\n')
print(len(out) // 2, 'structures,', len(COMMANDS) + 1, 'functions,', len(OPS), 'operations')
