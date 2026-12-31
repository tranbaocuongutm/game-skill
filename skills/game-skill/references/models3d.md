# 3D assets

Goal: models that match the look table and stay in budget. The pipeline is a script; a scene that only one person can export is a risk.

## Budget, per object on screen

| | Phone | Desktop |
|---|---|---|
| Hero | 5 to 10k triangles | 30 to 80k |
| Others | 1 to 3k | 10 to 20k |
| Prop | 100 to 800 | 500 to 5k |
| Bones | up to 60 | up to 120 |
| Materials per object | 1 | 1 to 3 |

Triangles are rarely the limit. Materials, shadows and overlapping transparency are.

## Order

1. **Block** with cubes at true size, 1 unit = 1 metre. Test in the engine from the game camera.
2. **Shape**: silhouette first, bevel the edges that catch light.
3. **UV**: one density for all, for example 512 px per metre. Small stylised props can share one palette texture and need no unwrapping.
4. **Texture**: base colour without baked light, roughness with variation, normal map from the detailed model.
5. **Rig**: names by convention, at most 4 influences per vertex, test the extremes: squat, arms up, twist.
6. **Animate**: loops start and end on the same pose. Decide on root motion or in place once, for all.
7. **Export**: glTF binary (`.glb`), transforms applied, origin at the feet, Godot's front is -Z in code and +Z for imported models: check one before exporting fifty.

## Made by code

Blender runs without a window, so an agent can build, export and picture props:

```bash
blender --background --python make_props.py -- out/
```

Parameters in, `.glb` and a turntable picture out. Good for modular walls, rocks, furniture, plants, buildings. Poor for faces.

## In the engine

- Suffixes at import: `-col` adds collision, `-colonly` replaces the mesh by it, `-noimp` leaves it out.
- Collision from boxes and capsules. Triangle meshes only for static ground.
- LODs are generated at import; look at them. Make a simple shadow mesh for heavy objects.
- Modular kits: one grid (say 2 m), pivots at the corner, one shared material.

## Check

Look at a sheet with four sides, wireframe and textures off. Then by script: triangles, materials, missing UVs, flipped normals, scale other than 1, texture larger than its class. Fail the build, not the player.

## Done when

One command rebuilds the folder, the report is clean, and beside the hero model the new one does not look like a guest.
