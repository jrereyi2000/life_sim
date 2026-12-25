// three's shading language without its (very strict) types: shader graphs read better untyped.
import * as TSL from 'three/tsl';
const t = TSL as any;
export const {
  Fn, If, Loop, Break, clamp, dot, float, floor, fract, max, min, mix, mod, pow, abs, sin, cos, exp, sqrt, normalize, length, cross, reflect, step, smoothstep, sign, select, normalWorld, normalView, normalLocal, positionWorld, positionLocal, positionView, positionGeometry, cameraPosition, cameraViewMatrix, texture, textureLoad, uniform, vec2, vec3, vec4, ivec2, uint, int, uv, attribute, vertexColor, normalMap, time, varying, instanceIndex, screenCoordinate, screenUV, screenSize, interleavedGradientNoise, vogelDiskSample, pass, mrt, output, velocity, metalness, roughness, directionToColor, colorToDirection, sample, context, builtinAOContext, pmremTexture, mx_noise_float, mx_fractal_noise_float, luminance, saturation, renderOutput, viewportUV, varyingProperty, emissive, reference, packNormalToRGB, unpackRGBToNormal, hash, cubeTexture, uniformArray, frontFacing, bumpMap, color, rand, triNoise3D, agxToneMapping, acesFilmicToneMapping, OnMaterialUpdate, nodeObject, modelWorldMatrix, instancedBufferAttribute,
} = t;
