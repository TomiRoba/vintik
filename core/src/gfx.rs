//! OpenGL ES 2.0 renderer, tuned for old phones: few draw calls, lighting per
//! vertex, one small shadow map, no post processing.

use crate::mesh::Vertex;
use crate::theme;
use glam::{Mat4, Vec3, Vec4};
use glow::HasContext;
use std::collections::HashMap;

pub type MeshId = usize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pass { Solid, Lit, Glass }

#[derive(Clone, Copy, Debug)]
pub struct Draw {
    pub mesh: MeshId,
    pub model: Mat4,
    pub pass: Pass,
    /// Multiplied with the colour, w is the opacity.
    pub tint: Vec4,
    /// 0 to 1: rust and soot.
    pub worn: f32,
    /// Added on top, for hints and lamps.
    pub glow: f32,
    pub shadow: bool,
}

impl Draw {
    pub fn new(mesh: MeshId, model: Mat4, pass: Pass) -> Draw {
        Draw { mesh, model, pass, tint: Vec4::ONE, worn: 0.0, glow: 0.0, shadow: pass != Pass::Glass }
    }
}

pub struct Light {
    pub sun: Vec3,
    pub sun_color: Vec3,
    pub above: Vec3,
    pub below: Vec3,
    /// Colour of shadows on the table.
    pub shade: Vec3,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Flat {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub col: [u8; 4],
}

/// A run of interface triangles with one texture.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    /// None: font atlas. Some: picture of an object.
    pub picture: Option<usize>,
    pub count: usize,
}

struct Program {
    id: glow::Program,
    uniforms: HashMap<&'static str, glow::UniformLocation>,
}

impl Program {
    fn at(&self, name: &str) -> Option<&glow::UniformLocation> {
        self.uniforms.get(name)
    }
}

struct Target {
    fbo: glow::Framebuffer,
    tex: glow::Texture,
    depth: glow::Renderbuffer,
}

pub const ATLAS: usize = 1024;
pub const PICTURE: i32 = 512;

pub struct Gfx {
    gl: glow::Context,
    mesh: Program,
    ground: Program,
    caster: Program,
    flat: Program,
    image: Program,
    buffers: Vec<Option<(glow::Buffer, i32)>>,
    stream: glow::Buffer,
    brush: glow::Texture,
    table: glow::Texture,
    atlas: glow::Texture,
    shadow: Option<Target>,
    pictures: HashMap<usize, Target>,
    pub picture_size: i32,
    highp: bool,
    soft: bool,
    shadow_size: i32,
    pub calls: u32,
}

impl Gfx {
    /// # Safety
    /// The context has to be current and support OpenGL ES 2.0.
    pub unsafe fn new(gl: glow::Context, tier: u8) -> Result<Gfx, String> {
        let highp = gl.get_shader_precision_format(glow::FRAGMENT_SHADER, glow::HIGH_FLOAT).is_some_and(|p| p.precision >= 23);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        let (shadow_size, soft) = shadows(tier);
        let brush = texture(&gl, theme::BRUSH as i32, glow::RGB, Some(&theme::brush()), true)?;
        let table = texture(&gl, theme::TABLE as i32, glow::RGB, None, false)?;
        let atlas = texture(&gl, ATLAS as i32, glow::ALPHA, Some(&vec![0; ATLAS * ATLAS]), false)?;
        let mut g = Gfx {
            mesh: mesh_program(&gl, highp && shadow_size > 0, soft, "")?,
            ground: mesh_program(&gl, highp && shadow_size > 0, soft, "#define GROUND\n")?,
            caster: program(&gl, CASTER_VS, CASTER_FS)?,
            flat: program(&gl, FLAT_VS, FLAT_FS)?,
            image: program(&gl, FLAT_VS, IMAGE_FS)?,
            buffers: vec![],
            stream: gl.create_buffer()?,
            brush, table, atlas,
            shadow: None,
            pictures: HashMap::new(),
            picture_size: PICTURE,
            highp, soft, shadow_size,
            calls: 0,
            gl,
        };
        g.make_shadow();
        Ok(g)
    }

    pub fn set_tier(&mut self, tier: u8) {
        let (size, soft) = shadows(tier);
        if (size, soft) == (self.shadow_size, self.soft) {
            return;
        }
        (self.shadow_size, self.soft) = (size, soft);
        unsafe {
            for (old, extra) in [(&mut self.mesh, ""), (&mut self.ground, "#define GROUND\n")] {
                if let Ok(p) = mesh_program(&self.gl, self.highp && size > 0, soft, extra) {
                    self.gl.delete_program(old.id);
                    *old = p;
                }
            }
            self.make_shadow();
        }
    }

    unsafe fn make_shadow(&mut self) {
        if let Some(s) = self.shadow.take() {
            self.free(s);
        }
        if self.highp && self.shadow_size > 0 {
            self.shadow = self.target(self.shadow_size, glow::NEAREST).ok();
        }
    }

    unsafe fn free(&self, t: Target) {
        self.gl.delete_framebuffer(t.fbo);
        self.gl.delete_texture(t.tex);
        self.gl.delete_renderbuffer(t.depth);
    }

    unsafe fn target(&self, size: i32, filter: u32) -> Result<Target, String> {
        let gl = &self.gl;
        let t = Target { fbo: gl.create_framebuffer()?, tex: texture(gl, size, glow::RGBA, None, false)?, depth: gl.create_renderbuffer()? };
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, filter as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, filter as i32);
        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(t.depth));
        gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT16, size, size);
        let old = framebuffer(gl);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.fbo));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t.tex), 0);
        gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(t.depth));
        let ok = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
        gl.bind_framebuffer(glow::FRAMEBUFFER, old);
        if ok { Ok(t) } else { self.free(t); Err("incomplete framebuffer".into()) }
    }

    pub fn add(&mut self, v: &[Vertex]) -> MeshId {
        let id = self.buffers.iter().position(Option::is_none).unwrap_or_else(|| {
            self.buffers.push(None);
            self.buffers.len() - 1
        });
        unsafe {
            let b = self.gl.create_buffer().expect("buffer");
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(b));
            self.gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(v), glow::STATIC_DRAW);
            self.buffers[id] = Some((b, v.len() as i32));
        }
        id
    }

    pub fn update(&mut self, id: MeshId, v: &[Vertex]) {
        if let Some((b, n)) = &mut self.buffers[id] {
            *n = v.len() as i32;
            unsafe {
                self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(*b));
                self.gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(v), glow::DYNAMIC_DRAW);
            }
        }
    }

    pub fn remove(&mut self, id: MeshId) {
        if let Some((b, _)) = self.buffers[id].take() {
            unsafe { self.gl.delete_buffer(b) };
        }
    }

    pub fn paint_table(&mut self, rgb: &[u8]) {
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.table));
            let n = theme::TABLE as i32;
            self.gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGB as i32, n, n, 0, glow::RGB, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(rgb)));
        }
    }

    pub fn glyph(&mut self, x: usize, y: usize, w: usize, h: usize, alpha: &[u8]) {
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas));
            self.gl.tex_sub_image_2d(
                glow::TEXTURE_2D, 0, x as i32, y as i32, w as i32, h as i32, glow::ALPHA, glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(alpha)),
            );
        }
    }

    pub fn has_picture(&self, id: usize) -> bool {
        self.pictures.contains_key(&id)
    }

    /// The object looks different now, so its picture has to be taken again.
    pub fn forget_picture(&mut self, id: usize) {
        if let Some(t) = self.pictures.remove(&id) {
            unsafe { self.free(t) };
        }
    }

    /// Renders an object into a texture for the shelf.
    pub fn take_picture(&mut self, id: usize, vp: Mat4, eye: Vec3, light: &Light, draws: &[Draw]) {
        unsafe {
            let Ok(t) = self.target(self.picture_size, glow::LINEAR) else { return };
            let old = framebuffer(&self.gl);
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.fbo));
            self.gl.viewport(0, 0, self.picture_size, self.picture_size);
            self.gl.clear_color(0.0, 0.0, 0.0, 0.0);
            self.gl.depth_mask(true);
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            // A light matrix far away: nothing is in shadow.
            self.meshes(vp, eye, light, Mat4::from_translation(Vec3::splat(9.0)), draws);
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, old);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(t.tex));
            self.gl.generate_mipmap(glow::TEXTURE_2D);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
            self.pictures.insert(id, t);
        }
    }

    /// Draws the table and the objects. `radius` is the area around `center` which can have shadows.
    pub fn scene(&mut self, size: (i32, i32), vp: Mat4, eye: Vec3, light: &Light, table: Option<MeshId>, draws: &[Draw], center: Vec3, radius: f32) {
        self.calls = 0;
        let lv = Mat4::look_at_rh(center + light.sun * 12.0, center, Vec3::Z);
        let lp = Mat4::orthographic_rh_gl(-radius, radius, -radius, radius, 1.0, 24.0) * lv;
        unsafe {
            if let Some(s) = &self.shadow {
                let gl = &self.gl;
                let old = framebuffer(gl);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(s.fbo));
                gl.viewport(0, 0, self.shadow_size, self.shadow_size);
                gl.disable(glow::BLEND);
                gl.enable(glow::DEPTH_TEST);
                gl.depth_mask(true);
                gl.disable(glow::CULL_FACE);
                gl.clear_color(1.0, 1.0, 1.0, 1.0);
                gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
                gl.use_program(Some(self.caster.id));
                for d in draws.iter().filter(|d| d.shadow) {
                    let Some((b, n)) = self.buffers[d.mesh] else { continue };
                    gl.uniform_matrix_4_f32_slice(self.caster.at("uVP"), false, &(lp * d.model).to_cols_array());
                    bind(gl, b);
                    gl.draw_arrays(glow::TRIANGLES, 0, n);
                    self.calls += 1;
                }
                gl.bind_framebuffer(glow::FRAMEBUFFER, old);
            }
            let gl = &self.gl;
            gl.viewport(0, 0, size.0, size.1);
            gl.depth_mask(true);
            gl.clear_color(0.2, 0.2, 0.25, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            if let Some(t) = table {
                // The picture already contains the light, only shadows are added.
                self.setup(&self.ground, vp, eye, light, lp, self.table);
                self.gl.uniform_3_f32(self.ground.at("uShade"), light.shade.x, light.shade.y, light.shade.z);
                self.gl.active_texture(glow::TEXTURE2);
                self.gl.bind_texture(glow::TEXTURE_2D, Some(self.brush));
                self.gl.uniform_1_i32(self.ground.at("uBrush"), 2);
                self.gl.active_texture(glow::TEXTURE0);
                Self::one(&self.gl, &self.ground, &self.buffers, &Draw::new(t, Mat4::IDENTITY, Pass::Solid));
                self.calls += 1;
            }
            self.meshes(vp, eye, light, lp, draws);
        }
    }

    unsafe fn setup(&self, p: &Program, vp: Mat4, eye: Vec3, light: &Light, lp: Mat4, tex: glow::Texture) {
        let gl = &self.gl;
        gl.disable(glow::BLEND);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LEQUAL);
        gl.enable(glow::CULL_FACE);
        gl.cull_face(glow::BACK);
        gl.use_program(Some(p.id));
        gl.uniform_matrix_4_f32_slice(p.at("uVP"), false, &vp.to_cols_array());
        gl.uniform_matrix_4_f32_slice(p.at("uLight"), false, &lp.to_cols_array());
        for (n, v) in [("uEye", eye), ("uSun", light.sun), ("uSunCol", light.sun_color), ("uAbove", light.above), ("uBelow", light.below)] {
            gl.uniform_3_f32(p.at(n), v.x, v.y, v.z);
        }
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, self.shadow.as_ref().map(|s| s.tex));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.uniform_1_i32(p.at("uTex"), 0);
        gl.uniform_1_i32(p.at("uShadow"), 1);
        gl.uniform_1_f32(p.at("uSize"), self.shadow_size as f32);
    }

    unsafe fn meshes(&mut self, vp: Mat4, eye: Vec3, light: &Light, lp: Mat4, draws: &[Draw]) {
        self.setup(&self.mesh, vp, eye, light, lp, self.brush);
        for d in draws.iter().filter(|d| d.pass != Pass::Glass) {
            Self::one(&self.gl, &self.mesh, &self.buffers, d);
            self.calls += 1;
        }
        self.gl.enable(glow::BLEND);
        self.gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        self.gl.depth_mask(false);
        for d in draws.iter().filter(|d| d.pass == Pass::Glass) {
            Self::one(&self.gl, &self.mesh, &self.buffers, d);
            self.calls += 1;
        }
        self.gl.depth_mask(true);
    }

    unsafe fn one(gl: &glow::Context, p: &Program, buffers: &[Option<(glow::Buffer, i32)>], d: &Draw) {
        let Some((b, n)) = buffers[d.mesh] else { return };
        gl.uniform_matrix_4_f32_slice(p.at("uModel"), false, &d.model.to_cols_array());
        gl.uniform_4_f32(p.at("uTint"), d.tint.x, d.tint.y, d.tint.z, d.tint.w);
        gl.uniform_3_f32(p.at("uMood"), d.worn, d.glow, if d.pass == Pass::Lit { 1.0 } else { 0.0 });
        bind(gl, b);
        gl.draw_arrays(glow::TRIANGLES, 0, n);
    }

    pub fn interface(&mut self, size: (i32, i32), verts: &[Flat], runs: &[Run]) {
        if verts.is_empty() {
            return;
        }
        let gl = &self.gl;
        unsafe {
            gl.viewport(0, 0, size.0, size.1);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.stream));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(verts), glow::STREAM_DRAW);
            for i in 0..3 {
                gl.enable_vertex_attrib_array(i);
            }
            gl.disable_vertex_attrib_array(3);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 20, 0);
            gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, 20, 8);
            gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_BYTE, true, 20, 16);
            let mut from = 0;
            for r in runs {
                let (p, tex) = match r.picture {
                    None => (&self.flat, Some(self.atlas)),
                    Some(i) => (&self.image, self.pictures.get(&i).map(|t| t.tex)),
                };
                if tex.is_some() {
                    gl.use_program(Some(p.id));
                    gl.uniform_2_f32(p.at("uView"), size.0 as f32, size.1 as f32);
                    gl.uniform_1_i32(p.at("uTex"), 0);
                    gl.bind_texture(glow::TEXTURE_2D, tex);
                    gl.draw_arrays(glow::TRIANGLES, from, r.count as i32);
                    self.calls += 1;
                }
                from += r.count as i32;
            }
        }
    }

    /// RGBA pixels of the last frame, bottom row first.
    pub fn read(&self, w: i32, h: i32) -> Vec<u8> {
        let mut out = vec![0; (w * h * 4) as usize];
        unsafe {
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut out)));
        }
        out
    }
}

/// Shadow map size and soft edges for a quality from 0 to 2.
fn shadows(tier: u8) -> (i32, bool) {
    match tier {
        0 => (0, false),
        1 => (512, false),
        _ => (1024, true),
    }
}

fn as_bytes<T: Copy>(v: &[T]) -> &[u8] {
    // Only used with padding free vertex types.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}

unsafe fn bind(gl: &glow::Context, b: glow::Buffer) {
    gl.bind_buffer(glow::ARRAY_BUFFER, Some(b));
    for i in 0..4 {
        gl.enable_vertex_attrib_array(i);
    }
    gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 28, 0);
    gl.vertex_attrib_pointer_f32(1, 4, glow::BYTE, false, 28, 12);
    gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_BYTE, true, 28, 16);
    gl.vertex_attrib_pointer_f32(3, 2, glow::FLOAT, false, 28, 20);
}

unsafe fn framebuffer(gl: &glow::Context) -> Option<glow::Framebuffer> {
    let id = gl.get_parameter_i32(glow::FRAMEBUFFER_BINDING) as u32;
    std::num::NonZeroU32::new(id).map(glow::NativeFramebuffer)
}

unsafe fn texture(gl: &glow::Context, size: i32, format: u32, data: Option<&[u8]>, tiled: bool) -> Result<glow::Texture, String> {
    let t = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(t));
    gl.tex_image_2d(glow::TEXTURE_2D, 0, format as i32, size, size, 0, format, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(data));
    let (min, wrap) = if tiled { (glow::LINEAR_MIPMAP_LINEAR, glow::REPEAT) } else { (glow::LINEAR, glow::CLAMP_TO_EDGE) };
    if tiled {
        gl.generate_mipmap(glow::TEXTURE_2D);
    }
    for (k, v) in [(glow::TEXTURE_MIN_FILTER, min), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, wrap), (glow::TEXTURE_WRAP_T, wrap)] {
        gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
    }
    Ok(t)
}

unsafe fn mesh_program(gl: &glow::Context, shadows: bool, soft: bool, extra: &str) -> Result<Program, String> {
    let d = format!("{extra}{}{}", if shadows { "#define SHADOWS\n" } else { "" }, if soft { "#define SOFT\n" } else { "" });
    program(gl, MESH_VS, &format!("{d}{MESH_FS}"))
}

unsafe fn program(gl: &glow::Context, vs: &str, fs: &str) -> Result<Program, String> {
    let id = gl.create_program()?;
    let fs = format!("#ifdef GL_FRAGMENT_PRECISION_HIGH\nprecision highp float;\n#else\nprecision mediump float;\n#endif\n{fs}");
    for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, &fs)] {
        let s = gl.create_shader(kind)?;
        gl.shader_source(s, &format!("#version 100\n{src}"));
        gl.compile_shader(s);
        if !gl.get_shader_compile_status(s) {
            return Err(format!("{}\n{src}", gl.get_shader_info_log(s)));
        }
        gl.attach_shader(id, s);
        gl.delete_shader(s);
    }
    for (i, names) in [["aPos", "aFlatPos"], ["aNrm", "aFlatUv"], ["aCol", "aFlatCol"], ["aUv", "aNone"]].iter().enumerate() {
        let name = if vs == FLAT_VS { names[1] } else { names[0] };
        gl.bind_attrib_location(id, i as u32, name);
    }
    gl.link_program(id);
    if !gl.get_program_link_status(id) {
        return Err(gl.get_program_info_log(id));
    }
    let mut uniforms = HashMap::new();
    for n in ["uVP", "uModel", "uLight", "uEye", "uSun", "uSunCol", "uAbove", "uBelow", "uTint", "uMood", "uTex", "uShadow", "uSize", "uView", "uShade", "uBrush"] {
        if let Some(l) = gl.get_uniform_location(id, n) {
            uniforms.insert(n, l);
        }
    }
    Ok(Program { id, uniforms })
}

const MESH_VS: &str = "
attribute vec3 aPos;
attribute vec4 aNrm;
attribute vec4 aCol;
attribute vec2 aUv;
uniform mat4 uVP, uModel, uLight;
uniform vec3 uEye, uSun, uSunCol, uAbove, uBelow, uMood;
uniform vec4 uTint;
varying vec4 vAmb;
varying vec3 vSun, vShadow;
varying vec2 vUv;
void main() {
    vec4 p = uModel * vec4(aPos, 1.0);
    vec3 n = normalize(mat3(uModel[0].xyz, uModel[1].xyz, uModel[2].xyz) * aNrm.xyz);
    vec3 col = aCol.rgb;
    float grey = dot(col, vec3(0.35, 0.5, 0.15));
    col = mix(col, vec3(0.42, 0.29, 0.22) * (0.35 + grey * 0.8), uMood.x);
    col *= uTint.rgb;
    float ndl = max(dot(n, uSun), 0.0);
    vec3 eye = normalize(uEye - p.xyz);
    float rim = 1.0 - max(dot(n, eye), 0.0);
    // Brighter towards the light and on edges, the way a brush would do it.
    float wash = 1.0 + clamp(dot(p.xyz - vec3(0.0, 1.6, 0.0), vec3(-0.05, 0.06, -0.05)), -0.16, 0.12);
    col = mix(col * wash, vec3(1.0, 0.97, 0.9), aNrm.w * 0.0014 * (1.0 - uMood.x));
    vec3 amb = mix(uBelow, uAbove, n.y * 0.5 + 0.5);
    vAmb.rgb = col * amb + uAbove * rim * rim * rim * 0.12;
    float shine = max(dot(n, normalize(uSun + eye)), 0.0);
    shine *= shine; shine *= shine; shine *= shine; shine *= shine;
    vSun = (col * ndl + shine * 0.13) * uSunCol;
    // Bulbs and screens: dull until they are switched on.
    float on = uMood.z * uMood.y;
    vAmb.rgb = mix(vAmb.rgb * (1.0 - 0.35 * uMood.z), col * 1.12, on);
    vSun *= 1.0 - on;
    vAmb.rgb += (1.0 - uMood.z) * uMood.y * vec3(0.42, 0.30, 0.12);
    vAmb.a = aCol.a * uTint.a;
    vShadow = (uLight * vec4(p.xyz + n * 0.035, 1.0)).xyz * 0.5 + 0.5;
    vUv = aUv;
    gl_Position = uVP * p;
}";

const MESH_FS: &str = "
varying vec4 vAmb;
varying vec3 vSun, vShadow;
varying vec2 vUv;
uniform sampler2D uTex;
#ifdef SHADOWS
uniform sampler2D uShadow;
uniform float uSize;
float tap(vec2 uv, float z) {
    return step(z, dot(texture2D(uShadow, uv).rgb, vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0)));
}
float lit() {
    vec2 e = abs(vShadow.xy - 0.5);
    if (max(e.x, e.y) > 0.49) return 1.0;
    float z = vShadow.z - 0.0016;
#ifdef SOFT
    float s = 1.0 / uSize;
    vec2 t = vShadow.xy * uSize - 0.5;
    vec2 f = fract(t);
    vec2 b = (floor(t) + 0.5) * s;
    // Nine taps weighted to a smooth 2x2 box.
    float r0 = tap(b + vec2(-s, -s), z) * (1.0 - f.x) + tap(b + vec2(0.0, -s), z) + tap(b + vec2(s, -s), z) + tap(b + vec2(2.0 * s, -s), z) * f.x;
    float r1 = tap(b + vec2(-s, 0.0), z) * (1.0 - f.x) + tap(b, z) + tap(b + vec2(s, 0.0), z) + tap(b + vec2(2.0 * s, 0.0), z) * f.x;
    float r2 = tap(b + vec2(-s, s), z) * (1.0 - f.x) + tap(b + vec2(0.0, s), z) + tap(b + vec2(s, s), z) + tap(b + vec2(2.0 * s, s), z) * f.x;
    return (r0 * (1.0 - f.y) + r1 + r2 * f.y) / 6.0;
#else
    return tap(vShadow.xy, z);
#endif
}
#else
float lit() { return 1.0; }
#endif
#ifdef GROUND
uniform vec3 uShade;
uniform sampler2D uBrush;
void main() {
    vec3 c = texture2D(uTex, vUv).rgb * texture2D(uBrush, vUv * 9.0).rgb * 1.06;
    gl_FragColor = vec4(c * mix(uShade, vec3(1.0), lit()), 1.0);
}
#else
void main() {
    vec3 c = (vAmb.rgb + vSun * lit()) * texture2D(uTex, vUv).rgb;
    gl_FragColor = vec4(c, vAmb.a);
}
#endif";

const CASTER_VS: &str = "
attribute vec3 aPos;
uniform mat4 uVP;
varying float vZ;
void main() {
    gl_Position = uVP * vec4(aPos, 1.0);
    vZ = gl_Position.z * 0.5 + 0.5;
}";

const CASTER_FS: &str = "
varying float vZ;
void main() {
    vec3 e = fract(min(vZ, 0.99999) * vec3(1.0, 255.0, 65025.0));
    e.xy -= e.yz * (1.0 / 255.0);
    gl_FragColor = vec4(e, 1.0);
}";

const FLAT_VS: &str = "
attribute vec2 aFlatPos;
attribute vec2 aFlatUv;
attribute vec4 aFlatCol;
uniform vec2 uView;
varying vec2 vUv;
varying vec4 vCol;
void main() {
    vUv = aFlatUv;
    vCol = aFlatCol;
    vec2 p = aFlatPos / uView * 2.0 - 1.0;
    gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
}";

const FLAT_FS: &str = "
varying vec2 vUv;
varying vec4 vCol;
uniform sampler2D uTex;
void main() { gl_FragColor = vec4(vCol.rgb, vCol.a * texture2D(uTex, vUv).a); }";

const IMAGE_FS: &str = "
varying vec2 vUv;
varying vec4 vCol;
uniform sampler2D uTex;
void main() { gl_FragColor = texture2D(uTex, vUv) * vCol; }";
