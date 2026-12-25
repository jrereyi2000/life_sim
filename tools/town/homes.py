from plan import *

def kitchen(s, n, side, start, kind='plain', sw='oak'):
    if kind == 'small':
        a = ['fridge_basic:white', 'sink_kitchen:' + sw, 'counter_plain:' + sw, 'stove_basic:white', 'trash_kitchen:white']; c = 2.26
    elif kind == 'plain':
        a = ['fridge_basic:mint', 'counter_plain:' + sw, 'sink_kitchen:' + sw, 'counter_plain:' + sw, 'stove_basic:white', 'trash_kitchen:steel']; c = 1.24
    elif kind == 'rich5':
        a = ['fridge_family:steel', 'sink_kitchen:' + sw, 'dishwasher:steel', 'counter_plain:' + sw, 'stove_chef:steel', 'trash_kitchen:steel']; c = 3.1
    else:
        a = ['fridge_family:steel', 'counter_plain:' + sw, 'sink_kitchen:' + sw, 'dishwasher:steel', 'counter_plain:' + sw, 'stove_chef:steel', 'trash_kitchen:steel']; c = 1.46
    end = s.row(n, side, start, *a)
    s.on(n, side, start + c, 'coffee_maker', 'red' if kind == 'small' else 'steel')
    return end

def front(s, x, z, gx=None):
    """Path from the gate to a front door in the wall z, a mailbox and something green."""
    s.gate = [x + .5, 0.4]
    s.ground(x, 0, 1, z)
    s.at(x + 1.6, 0.9, 4, 'mailbox', 'red')

def green(s, *xs):
    for t in xs: s.at(t[1], t[2], 0, t[0])

def homes():
    L = []
    # 1. The Tully-Okafor house is the first house of the game, as it is.
    first = json.load(open(os.path.join(ROOT, 'data/worlds/first_house.json')))['lots'][0]
    first = dict(first, id='maple_cottage', name='Maple Cottage', about='A family house that smells of toast.', origin=[0, 0])
    L.append(first)

    # 2. Tall narrow family town house, two floors, comfortable.
    s = Lot('tall_house', 'The Tall House', 'home', 18, 20, 'wall_brick', ('gable', 42, '#4b4f5c'), 4200, 2, 'Brick, narrow, proud of its staircase.')
    s.room('hall', 3, 5, 3, 9, 'floor_oak', 'wall_navy'); s.room('living', 6, 5, 9, 5, 'floor_oak', 'wall_cream', ); s.room('kitchen', 6, 10, 7, 5, 'floor_tile_slate', 'wall_white')
    s.room('wc', 13, 10, 2, 5, 'floor_tile_white', 'wall_tile')
    s.door('x', 4, 5, sw='navy'); s.door('z', 6, 7, 'archway'); s.door('x', 11, 10, 'archway'); s.door('z', 13, 13); s.door('x', 9, 15, 'door_glass'); front(s, 4, 5)
    s.at(3.6, 9.4, 4, 'stairs_straight', 'oak')
    s.side('hall', 'E', 5.5, 'dresser', 'walnut'); s.side('hall', 'E', 7.3, 'painting_small', 'portrait')
    s.lounge('living', 'E', 2.5, 'tv_large', 'sofa_three', 'navy', 2.5); s.side('living', 'N', 1.1, 'fireplace', 'white') ; s.side('living', 'S', 1.3, 'bookcase', 'walnut'); s.side('living', 'S', 2.45, 'bookcase', 'walnut')
    s.at(7.4, 8.2, 2, 'armchair_reading', 'rust'); s.side('living', 'N', 8.4, 'plant_tall')
    kitchen(s, 'kitchen', 'W', 0.05, 'small', 'white'); s.table(10.2, 12.4, 'table_dining_six', 'walnut', 'chair_dining_padded', 'rust'); s.at(10.2, 12.4, 0, 'fruit_bowl')
    s.bath('wc', 'E', 0.3, 'toilet_basic', .3, 'sink_bathroom')
    s.room('land', 3, 5, 3, 9, 'floor_oak', 'wall_navy', 1); s.room('gang', 6, 9, 9, 1, 'floor_oak', 'wall_navy', 1); s.rooms['land']['open'] = 'gang'; s.room('parents', 6, 5, 5, 4, 'floor_carpet_blue', 'wall_paper_stripe', 1); s.room('teen', 11, 5, 4, 4, 'floor_pine', 'wall_mustard', 1)
    s.room('bath', 6, 10, 3, 4, 'floor_tile_white', 'wall_tile', 1); s.room('child', 9, 10, 6, 4, 'floor_carpet_cream', 'wall_blue', 1)
    s.door('x', 8, 9, level=1); s.door('x', 12, 9, level=1); s.door('x', 11, 10, level=1); s.door('x', 7, 10, level=1)
    s.side('land', 'E', 7.0, 'bookcase', 'white')
    s.side('parents', 'E', 1.9, 'bed_double', 'navy'); s.side('parents', 'S', 0.7, 'wardrobe', 'walnut'); s.side('parents', 'N', 0.8, 'dresser', 'walnut'); s.on('parents', 'N', 1.1, 'lamp_table', 'white', depth=.24)
    s.side('teen', 'N', 0.7, 'bed_single', 'rust'); s.desk('teen', 'N', 2.7, 'black', csw='rust'); s.side('teen', 'S', 3.3, 'wardrobe', 'white'); s.side('teen', 'E', 2.6, 'guitar_stand')
    s.bath('bath', 'S', 0.05, 'bathtub', .1, 'toilet_deluxe'); s.side('bath', 'E', 1.0, 'sink_bathroom')
    s.side('child', 'S', 0.7, 'bed_child', 'blue'); s.side('child', 'S', 2.4, 'toy_box'); s.side('child', 'E', 1.2, 'desk_school', 'oak'); s.at(14.05, 11.2, 2, 'chair_dining_oak', 'white'); s.side('child', 'S', 4.8, 'wardrobe', 'white')
    s.table(8.5, 17.4, 'table_garden', chair='chair_garden'); s.at(12.6, 17.2, 0, 'grill'); green(s, ('tree_birch', 15.5, 17.5), ('bush', 1.4, 4), ('flower_patch', 7.5, 4.4), ('flower_patch', 10, 4.4), ('tree_birch', 14.5, 2.2))
    L.append(s)

    # 3. The Harcourt villa: big, two floors, more rooms than people.
    s = Lot('villa', 'Larkspur House', 'home', 22, 22, 'wall_white', ('hip', 28, '#59616b'), 9000, 2, 'Built to be admired from across the road.')
    s.room('hall', 8, 5, 5, 6, 'floor_stone', 'wall_cream', ); s.room('living', 2, 5, 6, 10, 'floor_walnut', 'wall_sage'); s.room('dining', 13, 5, 7, 5, 'floor_walnut', 'wall_terracotta')
    s.room('kitchen', 13, 10, 7, 5, 'floor_tile_checker', 'wall_white'); s.room('study', 8, 11, 5, 4, 'floor_walnut', 'wall_wood')
    s.rooms['hall']['lamp'] = s.rooms['dining']['lamp'] = 'lamp_ceiling_grand'
    s.door('x', 9, 5, sw='black'); s.door('z', 8, 7, 'archway'); s.door('z', 13, 5, 'archway'); s.door('x', 16, 10, 'archway'); s.door('x', 9, 11); s.door('x', 18, 15, 'door_glass'); s.door('x', 4, 15, 'door_glass'); front(s, 9, 5)
    s.at(12.4, 8.25, 0, 'stairs_straight', 'white'); s.side('hall', 'W', 4.6, 'sculpture', 'bronze')
    s.lounge('living', 'W', 3.0, 'tv_large', 'sofa_three', 'cream', 2.4, stand='walnut', coffee='walnut'); s.side('living', 'S', 1.0, 'plant_tall'); s.side('living', 'E', 7.6, 'piano_upright', 'black'); s.side('living', 'W', 6.6, 'fireplace', 'stone')
    s.at(4.3, 11.0, 7, 'armchair_reading', 'charcoal'); s.at(4.3, 12.9, 5, 'armchair_reading', 'charcoal'); s.side('living', 'N', 4.6, 'painting_large', 'harbour')
    s.table(16.5, 7.4, 'table_dining_six', 'walnut', 'chair_dining_padded', 'cream'); s.at(16.5, 7.4, 0, 'vase_flowers', 'white'); s.side('dining', 'E', 2.6, 'painting_large', 'hills'); s.side('dining', 'S', 5.8, 'dresser', 'walnut'); s.side('dining', 'N', 5.6, 'plant_tall')
    kitchen(s, 'kitchen', 'E', 0.02, 'rich5', 'white'); s.at(16.0, 12.5, 2, 'counter_island', 'white'); s.side('kitchen', 'W', 1.6, 'cabinet_wall', 'white')
    s.desk('study', 'E', 2.4, 'walnut', csw='charcoal'); s.side('study', 'S', 0.8, 'bookcase', 'walnut'); s.side('study', 'S', 1.85, 'bookcase', 'walnut'); s.at(9.0, 13.0, 1, 'armchair_reading', 'rust')
    s.room('land', 8, 5, 5, 6, 'floor_walnut', 'wall_cream', 1); s.room('master', 2, 5, 6, 6, 'floor_carpet_cream', 'wall_rose', 1); s.room('mbath', 2, 11, 6, 4, 'floor_tile_slate', 'wall_tile', 1); s.room('son', 13, 5, 7, 5, 'floor_carpet_blue', 'wall_navy', 1)
    s.room('guest', 13, 10, 7, 5, 'floor_carpet_cream', 'wall_paper_leaf', 1); s.room('bath', 8, 11, 5, 4, 'floor_tile_white', 'wall_tile', 1)
    s.door('z', 8, 9, level=1); s.door('x', 4, 11, level=1); s.door('z', 13, 5, level=1); s.door('x', 9, 11, level=1); s.door('x', 14, 10, level=1); s.door('z', 13, 13, level=1)
    s.side('master', 'W', 2.4, 'bed_grand', 'cream'); s.side('master', 'N', 3.6, 'dresser', 'white'); s.side('master', 'E', 1.4, 'wardrobe', 'white'); s.side('master', 'W', 5.0, 'painting_small', 'hills')
    s.side('mbath', 'S', 1.0, 'bathtub'); s.side('mbath', 'S', 3.0, 'shower_rain'); s.side('mbath', 'E', 1.2, 'toilet_deluxe'); s.side('mbath', 'E', 2.6, 'sink_bathroom')
    s.side('son', 'E', 1.7, 'bed_double', 'charcoal'); s.side('son', 'N', 2.6, 'treadmill'); s.desk('son', 'S', 3.8, 'black', csw='charcoal'); s.side('son', 'E', 3.6, 'wardrobe', 'black')
    s.side('guest', 'E', 1.6, 'bed_double', 'sage'); s.side('guest', 'S', 1.4, 'dresser', 'oak'); s.side('guest', 'S', 3.8, 'painting_small', 'harbour')
    s.bath('bath', 'S', .4, 'toilet_deluxe', .4, 'sink_bathroom', .3, 'shower_rain')
    s.table(5.5, 18.4, 'table_garden', 'white', 'chair_garden', 'white'); s.at(10, 19.5, 0, 'sculpture', 'stone'); s.at(14, 18.5, 0, 'garden_bed'); s.at(16, 18.5, 0, 'garden_bed')
    green(s, ('tree_oak', 19.5, 19.5), ('bush', 4, 4.2), ('bush', 6, 4.2), ('bush', 15, 4.2), ('bush', 17, 4.2), ('tree_birch', 3, 2), ('tree_birch', 19, 2))
    L.append(s)

    # 4. A bungalow for two who dislike stairs.
    s = Lot('bungalow', 'The Bungalow', 'home', 16, 17, 'wall_siding', ('hip', 24, '#6d7a55'), 2200, 1, 'Everything within twelve steps.')
    s.room('living', 2, 5, 6, 8, 'floor_carpet_cream', 'wall_paper_leaf'); s.room('kitchen', 8, 5, 6, 4, 'floor_tile_checker', 'wall_mustard'); s.room('bath', 8, 9, 2, 4, 'floor_tile_white', 'wall_tile'); s.room('bed', 10, 9, 4, 4, 'floor_carpet_blue', 'wall_rose')
    s.door('x', 3, 5, sw='green'); s.door('z', 8, 7, 'archway'); s.door('z', 8, 11); s.door('x', 12, 9); s.door('x', 4, 13, 'door_glass'); front(s, 3, 5)
    s.lounge('living', 'W', 5.6, 'tv_small', 'sofa_two', 'rust', 2.1, 'rug_large'); s.side('living', 'W', 2.0, 'fireplace', 'brick'); s.at(4.6, 7.6, 7, 'armchair_reading', 'sage'); s.side('living', 'N', 4.4, 'bookcase', 'oak'); s.side('living', 'E', 7.4, 'lamp_floor')
    kitchen(s, 'kitchen', 'N', .9, 'plain', 'oak'); s.table(11.8, 7.6, 'table_dining_four'); s.at(11.8, 7.6, 0, 'vase_flowers', 'coral')
    s.bath('bath', 'S', .06, 'shower_basic', .1, 'toilet_basic'); s.side('bath', 'E', .7, 'sink_bathroom')
    s.side('bed', 'S', 1.7, 'bed_double', 'sage'); s.side('bed', 'N', .7, 'wardrobe', 'oak'); s.side('bed', 'E', 1.3, 'dresser', 'oak')
    s.at(6.5, 15.3, 0, 'garden_bed'); s.at(8.3, 15.3, 0, 'garden_bed'); s.at(10.1, 15.3, 0, 'garden_bed'); s.at(13, 15, 4, 'bench_park', 'oak')
    green(s, ('flower_patch', 5, 4.4), ('flower_patch', 9, 4.4), ('flower_patch', 11, 4.4), ('tree_oak', 13.5, 2.5), ('bush', 1, 2))
    L.append(s)

    # 5. Small, poor, crowded and loved.
    s = Lot('narrow_house', 'Narrow House', 'home', 14, 17, 'wall_wood', ('gable', 36, '#7a5a48'), 1300, 1, 'Two rooms too few. Drawings on every wall.')
    s.room('main', 2, 4, 6, 6, 'floor_pine', 'wall_cream'); s.room('kitchen', 8, 4, 4, 6, 'floor_concrete', 'wall_blue'); s.room('kids', 2, 10, 4, 4, 'floor_pine', 'wall_mustard'); s.room('bath', 6, 10, 2, 4, 'floor_concrete', 'wall_white'); s.room('bed', 8, 10, 4, 4, 'floor_pine', 'wall_sage')
    s.door('x', 4, 4, sw='oak'); s.door('z', 8, 8, 'archway'); s.door('x', 3, 10); s.door('x', 6, 10); s.door('x', 10, 10); front(s, 4, 4)
    s.lounge('main', 'W', 2.4, 'tv_small', 'sofa_two', 'charcoal', 2.0, 'rug_round'); s.side('main', 'E', 1.4, 'bookcase', 'oak'); s.side('main', 'W', 4.6, 'photo_frames', 'white')
    kitchen(s, 'kitchen', 'E', .1, 'small', 'oak'); s.table(9.2, 6.3, 'table_dining_four', chair='chair_dining_oak', turn=1)
    s.side('kids', 'W', 2.9, 'bed_child', 'coral'); s.side('kids', 'E', 1.4, 'toy_box'); s.side('kids', 'S', 3.2, 'crib', 'white')
    s.at(11.1, 11.25, 6, 'bed_child', 'mint')
    s.bath('bath', 'S', .06, 'shower_basic', .1, 'toilet_basic'); s.side('bath', 'W', .9, 'sink_bathroom')
    s.side('bed', 'S', 2.6, 'bed_single', 'cream'); s.side('bed', 'W', 2.8, 'wardrobe', 'oak')
    s.at(3.5, 15.6, 0, 'garden_bed'); s.at(9.5, 15.6, 0, 'swing_set'); green(s, ('tree_birch', 12.5, 2), ('bush', 1.2, 3.2), ('flower_patch', 6.6, 3.4))
    L.append(s)

    # 6. Three young people, one bathroom rota.
    s = Lot('flatshare', 'Number Nine', 'home', 17, 20, 'wall_terracotta', ('flat', 0, '#3b3b42'), 2600, 2, 'Rented by three people who each own one chair.')
    s.room('big', 3, 5, 8, 9, 'floor_concrete', 'wall_brick'); s.room('kitchen', 11, 5, 4, 9, 'floor_tile_checker', 'wall_mustard')
    s.rooms['big']['open'] = 'kitchen'; s.rooms['kitchen']['open'] = 'big'
    s.door('x', 6, 5, 'door_glass', 'black'); s.door('x', 9, 14, 'door_glass', 'black'); front(s, 6, 5)
    s.at(3.6, 9.5, 4, 'stairs_straight', 'black')
    s.side('big', 'S', 3.6, 'tv_stand', 'black'); s.on('big', 'S', 3.6, 'tv_small', depth=.21); s.at(6.6, 10.7, 0, 'sofa_three', 'rust'); s.at(6.6, 12.1, 0, 'table_coffee', 'black'); s.at(6.6, 12.0, 0, 'rug_large', 'rust'); s.at(8.75, 11.7, 6, 'armchair_reading', 'navy')
    s.side('big', 'N', 4.6, 'guitar_stand'); s.side('big', 'N', 6.4, 'easel'); s.side('big', 'N', 1.3, 'bookcase', 'black')
    kitchen(s, 'kitchen', 'E', .2, 'plain', 'black'); s.table(12.1, 8.2, 'table_dining_six', 'black', 'chair_dining_oak', 'black', turn=1)
    s.room('land', 3, 5, 3, 9, 'floor_pine', 'wall_white', 1); s.room('gang', 6, 9, 9, 1, 'floor_pine', 'wall_white', 1); s.rooms['land']['open'] = 'gang'; s.room('a', 6, 5, 4, 4, 'floor_pine', 'wall_terracotta', 1); s.room('b', 10, 5, 5, 4, 'floor_pine', 'wall_sage', 1); s.room('bath', 6, 10, 3, 4, 'floor_tile_white', 'wall_tile', 1); s.room('c', 9, 10, 6, 4, 'floor_pine', 'wall_navy', 1)
    s.door('x', 8, 9, level=1); s.door('x', 12, 9, level=1); s.door('x', 7, 10, level=1); s.door('x', 11, 10, level=1)
    s.side('a', 'N', .7, 'bed_single', 'rust'); s.desk('a', 'N', 2.7, 'black', csw='charcoal'); s.side('a', 'W', 3.3, 'wardrobe', 'black')
    s.side('b', 'E', 1.2, 'bed_single', 'sage'); s.side('b', 'N', 1.2, 'dresser', 'white'); s.side('b', 'S', 4.2, 'wardrobe', 'white')
    s.side('c', 'W', 2.2, 'bed_double', 'navy'); s.side('c', 'E', 2.8, 'wardrobe', 'oak'); s.side('c', 'S', 4.0, 'dresser', 'oak'); s.on('c', 'S', 4.0, 'stereo', depth=.24)
    s.bath('bath', 'S', .06, 'shower_basic', .15, 'toilet_basic', .1, 'sink_bathroom')
    s.table(5.5, 16.6, 'table_garden', chair='chair_garden'); s.at(10, 16.2, 0, 'grill'); green(s, ('tree_birch', 14.5, 17.5), ('bush', 9, 3.8), ('bush', 11.5, 3.8), ('bush', 13, 15.4))
    L.append(s)

    # 7. A modern box for two people with matching mugs.
    s = Lot('white_box', 'The White Box', 'home', 17, 18, 'wall_white', ('flat', 0, '#d9d9d6'), 5200, 1, 'Glass, straight lines, and nowhere to put the hoover.')
    s.room('living', 2, 5, 8, 6, 'floor_concrete', 'wall_white'); s.room('kitchen', 10, 5, 5, 6, 'floor_concrete', 'wall_sage'); s.room('hall', 6, 11, 2, 4, 'floor_concrete', 'wall_white'); s.room('bed', 2, 11, 4, 4, 'floor_carpet_cream', 'wall_navy'); s.room('bath', 8, 11, 3, 4, 'floor_tile_slate', 'wall_tile'); s.room('study', 11, 11, 4, 4, 'floor_walnut', 'wall_white')
    s.rooms['living']['open'] = 'kitchen'; s.rooms['kitchen']['open'] = 'living'
    for r in ('living', 'kitchen', 'bed', 'study'): s.rooms[r]['win'] = 'window_tall'
    s.door('x', 8, 5, 'door_glass', 'black'); s.door('x', 6, 11, 'archway'); s.door('z', 6, 13); s.door('z', 8, 13); s.door('x', 13, 11); s.door('x', 6, 15, 'door_glass', 'black'); front(s, 8, 5)
    s.lounge('living', 'W', 3.2, 'tv_large', 'sofa_three', 'charcoal', 2.5, stand='white', coffee='white'); s.side('living', 'N', 1.4, 'stereo') if 0 else None; s.side('living', 'S', 2.8, 'painting_large', 'abstract'); s.side('living', 'N', 5.0, 'plant_tall'); s.side('living', 'S', 5.2, 'easel_display') if 0 else None
    kitchen(s, 'kitchen', 'E', .1, 'rich', 'slate'); s.table(11.7, 7.6, 'table_dining_six', 'white', 'chair_dining_padded', 'charcoal', turn=1); s.at(11.7, 7.6, 0, 'candles', 'white')
    s.side('bed', 'W', 2.1, 'bed_grand', 'charcoal'); s.side('bed', 'E', .6, 'wardrobe', 'white')
    s.bath('bath', 'S', .06, 'shower_rain', .2, 'toilet_deluxe', .1, 'sink_bathroom')
    s.desk('study', 'S', 1.0, 'white', csw='cream'); s.side('study', 'E', 2.7, 'yoga_mat') if 0 else s.at(13.9, 12.9, 0, 'yoga_mat'); s.side('study', 'N', .7, 'bookcase', 'white')
    s.at(11, 16.6, 0, 'table_side', 'white'); s.at(9.8, 16.6, 0, 'chair_garden', 'black'); green(s, ('bush', 3, 4.2), ('bush', 4.4, 4.2), ('bush', 12, 4.2), ('tree_birch', 14.5, 2), ('sculpture', 3, 16.6))
    L.append(s)

    # 8. One big room with paint on the floor.
    s = Lot('loft', 'The Old Boathouse', 'home', 14, 18, 'wall_wood', ('gable', 48, '#2f4a4f'), 1800, 1, 'Was a boathouse. Still thinks it is.')
    s.room('studio', 2, 5, 10, 8, 'floor_pine', 'wall_white'); s.room('bath', 2, 13, 3, 3, 'floor_tile_slate', 'wall_blue'); s.room('store', 5, 13, 7, 3, 'floor_concrete', 'wall_wood')
    s.rooms['studio']['win'] = 'window_tall'
    s.door('x', 6, 5, 'door_glass', 'oak'); s.door('x', 4, 13); s.door('x', 8, 13, 'archway'); front(s, 6, 5)
    s.side('studio', 'W', 1.2, 'bed_single', 'navy'); s.side('studio', 'W', 3.4, 'dresser', 'oak'); s.side('studio', 'W', 5.4, 'bookcase', 'oak'); s.at(4.3, 9.9, 0, 'easel'); s.at(5.9, 9.9, 0, 'easel'); s.at(5.1, 8.0, 0, 'rug_round', 'navy'); s.at(4.6, 7.9, 1, 'armchair_reading', 'rust')
    kitchen(s, 'studio', 'E', 1.4, 'small', 'oak'); s.table(8.9, 7.6, 'table_dining_four', turn=1); s.side('studio', 'S', 8.4, 'painting_large', 'abstract')
    s.bath('bath', 'S', .06, 'shower_basic', .1, 'toilet_basic', .1, 'sink_bathroom'); s.side('store', 'S', 2.2, 'workbench'); s.side('store', 'E', 1.6, 'wardrobe', 'oak') ; s.side('store', 'S', 4.4, 'painting_small', 'harbour')
    s.at(3.2, 3.2, 0, 'bench_park', 'white') ; green(s, ('tree_birch', 11.5, 2.5), ('bush', 9.5, 4))
    L.append(s)

    # 9. Big old house, big young family, vegetables everywhere.
    s = Lot('garden_house', 'Beanstalk House', 'home', 22, 21, 'wall_siding', ('gable', 38, '#8a4a3a'), 3400, 1, 'Boots by the door, beans up the wall.')
    s.room('kitchen', 3, 5, 8, 6, 'floor_stone', 'wall_mustard'); s.room('living', 11, 5, 8, 6, 'floor_oak', 'wall_terracotta'); s.room('hall', 3, 11, 16, 2, 'floor_oak', 'wall_cream'); s.room('parents', 3, 13, 5, 4, 'floor_carpet_cream', 'wall_sage'); s.room('bath', 8, 13, 3, 4, 'floor_tile_white', 'wall_tile'); s.room('kids', 11, 13, 5, 4, 'floor_pine', 'wall_blue'); s.room('small', 16, 13, 3, 4, 'floor_pine', 'wall_rose')
    s.door('x', 9, 5, sw='green'); s.door('z', 11, 7, 'archway'); s.door('x', 9, 11, 'archway'); s.door('x', 16, 11, 'archway'); s.door('x', 6, 13); s.door('x', 9, 13); s.door('x', 13, 13); s.door('x', 17, 13); s.door('z', 3, 11, sw='oak'); front(s, 9, 5)
    kitchen(s, 'kitchen', 'W', .5, 'plain', 'walnut'); s.table(7.4, 8.4, 'table_dining_six', 'oak', 'chair_dining_oak', 'walnut'); s.at(7.4, 8.4, 0, 'fruit_bowl'); s.side('kitchen', 'S', 4.4, 'cabinet_wall', 'walnut') if 0 else None
    s.lounge('living', 'E', 3.0, 'tv_small', 'sofa_three', 'sage', 2.6); s.side('living', 'N', 2.2, 'bookcase', 'oak'); s.side('living', 'S', 1.6, 'piano_upright', 'walnut')
    s.side('hall', 'S', 1.2, 'photo_frames', 'oak'); s.side('hall', 'E', 1.0, 'plant_fern')
    s.side('parents', 'W', 1.9, 'bed_double', 'rust'); s.side('parents', 'S', 4.35, 'wardrobe', 'oak'); s.side('parents', 'E', 1.6, 'crib', 'oak')
    s.bath('bath', 'S', .06, 'bathtub', .1, 'toilet_basic'); s.side('bath', 'E', 1.2, 'sink_bathroom')
    s.side('kids', 'W', 2.9, 'bed_single', 'mint') if 0 else s.side('kids', 'S', .7, 'bed_child', 'mint'); s.side('kids', 'S', 4.3, 'bed_child', 'coral'); s.side('kids', 'S', 2.5, 'toy_box'); s.side('kids', 'N', 1.0, 'wardrobe', 'white')
    s.side('small', 'S', .7, 'bed_single', 'cream'); s.side('small', 'E', 1.0, 'dresser', 'white')
    for i in range(4): s.at(4.5 + 1.9 * i, 19, 0, 'garden_bed')
    s.at(14.5, 19, 0, 'swing_set'); s.at(2, 14, 6, 'bench_park', 'oak') if 0 else None
    green(s, ('tree_oak', 19.8, 18.8), ('flower_patch', 5, 4.4), ('flower_patch', 7, 4.4), ('flower_patch', 13, 4.4), ('bush', 16, 4.2), ('tree_birch', 20.5, 2.5))
    L.append(s)

    # 10. Grandmother and grandchild.
    s = Lot('gable_cottage', 'Thimble Cottage', 'home', 15, 18, 'wall_paper_stripe' if 0 else 'wall_cream', ('gable', 46, '#5d6b8a'), 1700, 1, 'Crocheted from the inside.')
    s.room('living', 2, 5, 6, 5, 'floor_oak', 'wall_rose'); s.room('kitchen', 8, 5, 5, 5, 'floor_tile_checker', 'wall_paper_leaf'); s.room('gran', 2, 10, 4, 4, 'floor_carpet_cream', 'wall_paper_stripe'); s.room('bath', 6, 10, 2, 4, 'floor_tile_white', 'wall_tile'); s.room('teen', 8, 10, 5, 4, 'floor_pine', 'wall_navy')
    s.door('x', 6, 5, sw='blue'); s.door('z', 8, 7, 'archway'); s.door('x', 4, 10); s.door('x', 6, 10); s.door('x', 9, 10); front(s, 6, 5)
    s.side('living', 'W', 1.3, 'fireplace', 'white'); s.at(4.3, 6.7, 7, 'armchair_reading', 'rust'); s.side('living', 'W', 3.6, 'tv_stand', 'walnut'); s.on('living', 'W', 3.6, 'tv_small', depth=.21); s.at(5.4, 8.6, 6, 'sofa_two', 'cream'); s.at(4.0, 8.4, 0, 'rug_round', 'rust')
    kitchen(s, 'kitchen', 'E', .1, 'small', 'white'); s.table(9.6, 7.9, 'table_dining_four', 'white', 'chair_dining_padded', 'sage', turn=1); s.at(9.6, 7.9, 0, 'vase_flowers', 'violet')
    s.side('gran', 'W', 1.8, 'bed_double', 'cream'); s.side('gran', 'E', 3.0, 'wardrobe', 'walnut')
    s.bath('bath', 'S', .06, 'shower_basic', .1, 'toilet_basic'); s.side('bath', 'E', 1.4, 'sink_bathroom')
    s.side('teen', 'E', 2.9, 'bed_single', 'navy'); s.desk('teen', 'S', 1.2, 'oak', csw='sage'); s.side('teen', 'N', 3.6, 'wardrobe', 'oak')
    s.at(4, 16, 0, 'garden_bed'); s.at(6.2, 16, 0, 'garden_bed'); s.at(10.5, 16.2, 4, 'bench_park', 'white')
    green(s, ('flower_patch', 3.2, 4.4), ('flower_patch', 4.6, 4.4), ('flower_patch', 9.6, 4.4), ('flower_patch', 11, 4.4), ('tree_oak', 13, 2))
    L.append(s)

    # 11. For rent.
    s = Lot('starter_flat', 'The Empty One', 'home', 15, 16, 'wall_sage', ('gable', 30, '#6a4a3a'), 1500, 1, 'For rent. The tap drips in C sharp.')
    s.room('main', 2, 5, 7, 4, 'floor_oak', 'wall_white'); s.room('kitchen', 9, 5, 4, 4, 'floor_tile_white', 'wall_white'); s.room('bed', 2, 9, 5, 4, 'floor_carpet_blue', 'wall_white'); s.room('bath', 7, 9, 2, 4, 'floor_tile_white', 'wall_tile'); s.room('second', 9, 9, 4, 4, 'floor_carpet_cream', 'wall_white')
    s.door('x', 7, 5); s.door('z', 9, 7, 'archway'); s.door('x', 5, 9); s.door('x', 7, 9); s.door('x', 9, 9); front(s, 7, 5)
    s.side('main', 'W', 1.8, 'tv_stand', 'oak'); s.on('main', 'W', 1.8, 'tv_small', depth=.21); s.at(5.3, 6.8, 6, 'sofa_two', 'charcoal')
    kitchen(s, 'kitchen', 'E', .02, 'small', 'white'); s.table(10.6, 7.1, 'table_cafe', turn=1)
    s.side('bed', 'W', 2.2, 'bed_double', 'charcoal'); s.side('bed', 'S', 3.6, 'wardrobe', 'oak'); s.bath('bath', 'S', .06, 'shower_basic', .1, 'toilet_basic'); s.side('bath', 'W', 1.4, 'sink_bathroom')
    s.side('second', 'E', 2.6, 'bed_single', 'cream'); s.side('second', 'S', 1.0, 'dresser', 'white')
    green(s, ('bush', 3, 4), ('bush', 11, 4), ('tree_birch', 13.4, 2), ('tree_birch', 3, 14.6))
    L.append(s)
    return L
