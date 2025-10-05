@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    // triángulo que cubre toda la pantalla
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );
    return vec4<f32>(pos[vertex_index], 0.0, 1.0);
}

fn sdBox(p: vec3<f32>, b: vec3<f32>) -> f32 {
    let q = abs(p) - b;  
    return length(max(q, vec3f(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0);
}

fn sierpinski(p: vec3<f32>) -> f32 {
    var z = p;
    var scale = 2.0;
    let iterations = 50u;

    // Ajuste de centro del tetraedro (sin esto se ve diminuto o fuera de cámara)
    let offset = vec3<f32>(1.0, 1.0, 1.0);

    for (var i = 0u; i < iterations; i = i + 1u) {
        // Reflejar simétricamente hacia el interior del tetraedro
        if (z.x + z.y < 0.0) { z = vec3<f32>(-z.y, -z.x, z.z); }
        if (z.x + z.z < 0.0) { z = vec3<f32>(-z.z, z.y, -z.x); }
        if (z.y + z.z < 0.0) { z = vec3<f32>(z.x, -z.z, -z.y); }

        // Escalar hacia adentro
        z = z * scale - offset * (scale - 1.0);
    }

    // Normalización: evita valores diminutos
    let d = (length(z) - 1.0) / pow(scale, f32(iterations));
    return d;
}


fn mandelbulb(p: vec3<f32>) -> f32 {
    var z = p;
    var dr = 1.0;
    var r = 0.0;

    // Parámetros ajustables
    let power = 8.0;
    let bailout = 8.0;        // mayor bailout mejora estabilidad numérica
    let iterations = 100u;    // más iteraciones = más detalle

    for (var i = 0u; i < iterations; i = i + 1u) {
        r = length(z);

        // Evita división por cero o valores cercanos
        if (r < 1e-8) {
            continue;
        }

        if (r > bailout) {
            break;
        }

        // Coordenadas esféricas seguras
        let theta = acos(clamp(z.z / r, -1.0, 1.0)); // evita NaN
        let phi = atan2(z.y, z.x);

        // Derivada del radio (más precisa)
        let r_pow = pow(r, power - 1.0);
        dr = r_pow * power * dr + 1.0;

        // Potencia del radio
        let zr = r_pow * r;

        // Nueva posición
        let thetap = theta * power;
        let phip = phi * power;

        z = zr * vec3<f32>(
            sin(thetap) * cos(phip),
            sin(thetap) * sin(phip),
            cos(thetap)
        ) + p;
    }

    // Distancia estimada final — versión más estable
    return 0.5 * log(r) * r / dr;
}


fn map(p: vec3<f32>) -> f32 {
    return sierpinski(p);
}

fn calcNormal(p: vec3<f32>) -> vec3<f32> {
    let eps: f32 = 0.001;
    let nx = map(p + vec3f(eps, 0.0, 0.0)) - map(p - vec3f(eps, 0.0, 0.0));
    let ny = map(p + vec3f(0.0, eps, 0.0)) - map(p - vec3f(0.0, eps, 0.0));
    let nz = map(p + vec3f(0.0, 0.0, eps)) - map(p - vec3f(0.0, 0.0, eps));
    return normalize(vec3f(nx, ny, nz));
}

fn calcAO(p: vec3<f32>, n: vec3<f32>) -> f32 {
    var occlusion: f32 = 0.0;
    var scale: f32 = 1.0;

    for (var i = 1; i <= 5; i++) {
        let h = f32(i) * 0.1;
        let d = map(p + n * h);
        occlusion += (h - d) * scale;
        scale *= 0.5;
    }
    return clamp(1.0 - occlusion, 0.0, 1.0);
}

struct Camera {
    position: vec3<f32>,
    rotation: vec3<f32>,
    fov: f32,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<uniform> resolution: vec2<f32>;

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    let fov = camera.fov;
    let uv = (frag_coord.xy * 2.0 - resolution) / resolution.y;
    let ro = camera.position;

    var forward = normalize(camera.rotation);
    var right = normalize(cross(forward, vec3f(0.0, 1.0, 0.0)));
    var up = normalize(cross(right, forward));

    var rd = normalize(forward + (uv.x * right) + (uv.y * up));

    var t = 0.0;
    var i = 0;
    var p = vec3f(0.0);
    
    for (; i < 80; i++) {
        p = ro + rd * t;
        let d = map(p);
        t += d;
        if (d < 0.0001 || t > 100.0) { break; }
    }
    
    let hitPos = ro + rd * t;
    let lightDir = normalize(vec3f(100.0, -100.0, 0.0));
    
    var shadow: f32 = 1.0;
    var tShadow = 0.02;
    for (i = 0; i < 80; i++) {
        let pShadow = hitPos + lightDir * tShadow;
        let h = map(pShadow);
        shadow = min(shadow, 16.0 * h / tShadow);
        tShadow += h;
        if (h < 0.001 || tShadow > 100.0) { break; }
    }
    
    let n = calcNormal(hitPos);
    let ao = calcAO(hitPos, n);
    
    let directLight = shadow * max(dot(n, lightDir), 0.0);
    let ambientLight = 0.2 * ao;
    let lighting = directLight + ambientLight;
    
    let col = (0.5 + 0.5 * n) + lighting;
    return vec4<f32>(col, 1.0);
}

