import bpy

MAP = {
    'Waist': 'j_kosi', 'Spine_1': 'j_sebo_a', 'Spine_2': 'j_sebo_b', 'Spine_3': 'j_sebo_c',
    'Neck': 'j_kubi', 'Head': 'j_kao', 'Ear_1_L': 'j_kao', 'Ear_1_R': 'j_kao',
    'S_Tail_1': 'j_kosi', 'S_Tail_2': 'j_kosi', 'S_Tail_3': 'j_kosi',
}
for old, new in (('L', 'l'), ('R', 'r')):
    MAP.update({
        'Clavicle_' + old: 'j_sako_' + new,
        'Arm_1_' + old: 'j_ude_a_' + new, 'Arm_1_' + old + '_Sub': 'j_ude_a_' + new,
        'Arm_2_' + old: 'j_ude_b_' + new,
        'Leg_1_' + old: 'j_asi_a_' + new, 'Leg_1_' + old + '_Sub': 'j_asi_a_' + new,
        'Leg_2_' + old: 'j_asi_c_' + new, 'Leg_2_' + old + '_Sub': 'j_asi_c_' + new,
        'Ankle_' + old: 'j_asi_d_' + new, 'Toe_' + old: 'j_asi_e_' + new,
    })

obj = bpy.context.object
names = {g.index: g.name for g in obj.vertex_groups}
weights = []
for v in obj.data.vertices:
    total = {}
    for g in v.groups:
        if g.weight > 0:
            bone = MAP[names[g.group]]  # an error here names a group that is missing in MAP
            total[bone] = total.get(bone, 0) + g.weight
    weights.append(total)

obj.vertex_groups.clear()
for bone in sorted(set(MAP.values())):
    obj.vertex_groups.new(name=bone)
for i, total in enumerate(weights):
    for bone, w in total.items():
        obj.vertex_groups[bone].add([i], w, 'REPLACE')
print('Done:', len(obj.vertex_groups), 'groups')
