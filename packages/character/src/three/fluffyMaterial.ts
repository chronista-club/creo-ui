import * as THREE from 'three'
import type { CharacterShaderKind } from '../catalog'

export function createFluffyMaterial(
  color: string | number,
  opacity = 0.9,
  shader: CharacterShaderKind = 'fluffy',
): THREE.ShaderMaterial {
  const isGlossy = shader === 'glossy'
  const isMatte = shader === 'matte'
  const isToon = shader === 'toon'
  return new THREE.ShaderMaterial({
    uniforms: {
      uTime: { value: 0 },
      uColor: { value: new THREE.Color(color) },
      uOpacity: { value: opacity },
      uNoiseAmp: { value: shader === 'fluffy' ? 0.12 : isMatte || isGlossy ? 0.03 : 0 },
      uTransmittance: {
        value: shader === 'fluffy' ? 0.35 : isGlossy ? 0.25 : isToon ? 0.08 : 0.14,
      },
      uSpecular: { value: isGlossy ? 0.55 : 0.0 },
      uToon: { value: isToon ? 1.0 : 0.0 },
      uRimStrength: { value: isMatte || isToon ? 0.18 : 0.4 },
      uBacklightColor: { value: new THREE.Color(0xf5c842) },
    },
    vertexShader: `
      uniform float uTime;
      uniform float uNoiseAmp;
      varying vec3 vNormal;
      varying vec3 vWorldPos;

      vec3 mod289(vec3 x) { return x - floor(x * (1.0/289.0)) * 289.0; }
      vec4 mod289(vec4 x) { return x - floor(x * (1.0/289.0)) * 289.0; }
      vec4 permute(vec4 x) { return mod289(((x*34.0)+1.0)*x); }
      vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }

      float snoise(vec3 v) {
        const vec2 C = vec2(1.0/6.0, 1.0/3.0);
        const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);
        vec3 i = floor(v + dot(v, C.yyy));
        vec3 x0 = v - i + dot(i, C.xxx);
        vec3 g = step(x0.yzx, x0.xyz);
        vec3 l = 1.0 - g;
        vec3 i1 = min(g.xyz, l.zxy);
        vec3 i2 = max(g.xyz, l.zxy);
        vec3 x1 = x0 - i1 + C.xxx;
        vec3 x2 = x0 - i2 + C.yyy;
        vec3 x3 = x0 - D.yyy;
        i = mod289(i);
        vec4 p = permute(permute(permute(
          i.z + vec4(0.0, i1.z, i2.z, 1.0))
          + i.y + vec4(0.0, i1.y, i2.y, 1.0))
          + i.x + vec4(0.0, i1.x, i2.x, 1.0));
        float n_ = 0.142857142857;
        vec3 ns = n_ * D.wyz - D.xzx;
        vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
        vec4 x_ = floor(j * ns.z);
        vec4 y_ = floor(j - 7.0 * x_);
        vec4 x = x_ * ns.x + ns.yyyy;
        vec4 y = y_ * ns.x + ns.yyyy;
        vec4 h = 1.0 - abs(x) - abs(y);
        vec4 b0 = vec4(x.xy, y.xy);
        vec4 b1 = vec4(x.zw, y.zw);
        vec4 s0 = floor(b0)*2.0 + 1.0;
        vec4 s1 = floor(b1)*2.0 + 1.0;
        vec4 sh = -step(h, vec4(0.0));
        vec4 a0 = b0.xzyw + s0.xzyw*sh.xxyy;
        vec4 a1 = b1.xzyw + s1.xzyw*sh.zzww;
        vec3 p0 = vec3(a0.xy, h.x);
        vec3 p1 = vec3(a0.zw, h.y);
        vec3 p2 = vec3(a1.xy, h.z);
        vec3 p3 = vec3(a1.zw, h.w);
        vec4 norm = taylorInvSqrt(vec4(dot(p0,p0),dot(p1,p1),dot(p2,p2),dot(p3,p3)));
        p0 *= norm.x; p1 *= norm.y; p2 *= norm.z; p3 *= norm.w;
        vec4 m = max(0.6 - vec4(dot(x0,x0),dot(x1,x1),dot(x2,x2),dot(x3,x3)), 0.0);
        m = m * m;
        return 42.0 * dot(m*m, vec4(dot(p0,x0),dot(p1,x1),dot(p2,x2),dot(p3,x3)));
      }

      void main() {
        vNormal = normalize(normalMatrix * normal);
        float noise = uNoiseAmp > 0.0 ? snoise(position * 2.0 + uTime * 0.3) * uNoiseAmp : 0.0;
        vec3 displaced = position + normal * noise;
        vWorldPos = (modelMatrix * vec4(displaced, 1.0)).xyz;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(displaced, 1.0);
      }
    `,
    fragmentShader: `
      uniform vec3 uColor;
      uniform float uOpacity;
      uniform float uTransmittance;
      uniform float uSpecular;
      uniform float uToon;
      uniform float uRimStrength;
      uniform vec3 uBacklightColor;
      varying vec3 vNormal;
      varying vec3 vWorldPos;

      void main() {
        vec3 viewDir = normalize(cameraPosition - vWorldPos);
        float rim = 1.0 - max(dot(viewDir, vNormal), 0.0);
        rim = pow(rim, 2.0) * uRimStrength;
        float rawTop = vNormal.y * 0.15 + 0.85;
        float topLight = uToon > 0.5 ? (vNormal.y > -0.15 ? 1.0 : 0.76) : rawTop;
        vec3 lightDir = normalize(vec3(0.3, 0.8, -0.5));
        float transmit = max(0.0, dot(-viewDir, lightDir));
        transmit = pow(transmit, 2.0) * uTransmittance;
        vec3 backlight = uBacklightColor * transmit;
        float edgeGlow = pow(rim, 1.5) * uTransmittance * 0.6;
        vec3 edge = uBacklightColor * edgeGlow;
        vec3 keyLight = normalize(vec3(-0.35, 0.75, 0.85));
        vec3 halfVec = normalize(keyLight + viewDir);
        float spec = uSpecular > 0.0 ? pow(max(dot(vNormal, halfVec), 0.0), 28.0) * uSpecular : 0.0;
        vec3 color = uColor * topLight + rim * 0.2 + backlight + edge + vec3(spec);
        gl_FragColor = vec4(color, uOpacity);
      }
    `,
    transparent: true,
    side: THREE.FrontSide,
  })
}
