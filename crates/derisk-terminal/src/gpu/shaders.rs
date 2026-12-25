//! The shaders, and compiling them into the program.

use glow::HasContext;

use super::Error;

const VERTEX: &str = r#"
layout(location = 0) in vec4 rect;
layout(location = 1) in vec4 uv;
layout(location = 2) in vec4 color;
uniform vec2 viewport;
uniform vec2 atlas_size;
out vec2 v_uv;
out vec3 v_color;
flat out float v_solid;
void main() {
    // The four corners of a triangle strip, from the vertex number alone.
    vec2 corner = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1));
    vec2 position = rect.xy + corner * rect.zw;
    gl_Position = vec4(position / viewport * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    v_uv = (uv.xy + corner * uv.zw) / atlas_size;
    v_color = color.rgb;
    v_solid = color.a;
}
"#;

const FRAGMENT: &str = r#"
precision mediump float;
uniform sampler2D atlas;
in vec2 v_uv;
in vec3 v_color;
flat in float v_solid;
out vec4 out_color;
void main() {
    float a = v_solid > 0.5 ? 1.0 : texture(atlas, v_uv).r;
    out_color = vec4(v_color * a, a);
}
"#;

/// Compiles the program, in GLSL ES 3.00 or, on a desktop context, 3.30:
/// the same source, which uses nothing the two disagree on.
pub(super) unsafe fn program(gl: &glow::Context, es: bool) -> Result<glow::Program, Error> {
    let header = if es {
        "#version 300 es\n"
    } else {
        "#version 330 core\n"
    };
    // SAFETY: the caller has the context current.
    unsafe {
        let program = gl.create_program().map_err(Error::Shader)?;
        let mut shaders = Vec::new();
        for (kind, source) in [
            (glow::VERTEX_SHADER, VERTEX),
            (glow::FRAGMENT_SHADER, FRAGMENT),
        ] {
            let shader = gl.create_shader(kind).map_err(Error::Shader)?;
            gl.shader_source(shader, &format!("{header}{source}"));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(Error::Shader(gl.get_shader_info_log(shader)));
            }
            gl.attach_shader(program, shader);
            shaders.push(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            return Err(Error::Shader(gl.get_program_info_log(program)));
        }
        for shader in shaders {
            gl.detach_shader(program, shader);
            gl.delete_shader(shader);
        }
        Ok(program)
    }
}
