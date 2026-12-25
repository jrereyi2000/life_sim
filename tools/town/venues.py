from plan import *
from homes import green

def wcs(s, n, x, z, w=2, d=3, side='S', level=0):
    """A small washroom: toilet and basin on the wall opposite its door."""
    s.room(n, x, z, w, d, 'floor_tile_white', 'wall_tile', level)
    s.row(n, side, .1, 'toilet_basic', .35, 'sink_bathroom')

def venues():
    L = []
    def front(s, x, z, w=2):
        s.gate = [x + .5, 0.4]; s.ground(x - (w > 2), 0, w, z)

    s = Lot('corner_cafe', 'The Copper Kettle', 'cafe', 20, 22, 'wall_terracotta', ('hip', 30, '#3f5b52'), 5000, 1, 'Coffee, soup, and a stage the size of a door.')
    s.room('hall', 2, 6, 16, 8, 'floor_tile_checker', 'wall_cream'); s.room('kitchen', 2, 14, 8, 5, 'floor_tile_white', 'wall_tile'); wcs(s, 'wc1', 11, 16); wcs(s, 'wc2', 14, 16); s.room('back', 10, 14, 8, 2, 'floor_tile_checker', 'wall_terracotta')
    s.room('stockroom', 16, 16, 2, 3, 'floor_concrete', 'wall_white'); s.side('stockroom', 'S', 1.0, 'cabinet_wall'); s.rooms['hall']['win'] = 'window_tall'
    s.door('x', 9, 6, 'door_glass', 'oak'); s.door('x', 15, 6, 'door_glass', 'oak'); s.door('x', 8, 14); s.door('x', 14, 14, 'archway'); s.door('x', 12, 16); s.door('x', 14, 16); s.door('x', 16, 16); s.door('z', 10, 15) if 0 else None
    front(s, 9, 6)
    s.at(4.0, 11.6, 4, 'counter_cafe', 'oak'); s.at(5.62, 11.6, 4, 'counter_cafe', 'oak'); s.side('hall', 'S', 1.0, 'espresso_bar'); s.side('hall', 'S', 2.3, 'counter_plain', 'oak'); s.side('hall', 'S', 3.4, 'counter_plain', 'oak'); s.on('hall', 'S', 3.4, 'fruit_bowl')
    for x, z in ((4, 7.7), (7.2, 7.7)): s.table(x, z, 'table_cafe', 'walnut', 'chair_dining_oak', 'walnut', turn=1)
    s.table(12.2, 8.0, 'table_dining_four', 'walnut', 'chair_dining_oak', 'walnut'); s.table(12.2, 11.2, 'table_dining_four', 'walnut', 'chair_dining_oak', 'walnut'); s.table(9.0, 10.3, 'table_cafe', 'walnut', 'chair_dining_oak', 'walnut', turn=1)
    s.at(16.6, 12.6, 7, 'stage_mic'); s.side('hall', 'E', 5.0, 'piano_upright', 'black'); s.at(16.2, 12.4, 0, 'rug_round', 'rust'); s.at(16.3, 8.0, 6, 'sofa_two', 'rust'); s.side('hall', 'W', 3.0, 'painting_large', 'harbour'); s.at(17.2, 6.8, 0, 'plant_fern') if 0 else None
    s.row('kitchen', 'S', .1, 'fridge_family:steel', 'counter_plain:white', 'sink_kitchen:white', 'counter_plain:white', 'stove_chef:steel', 'stove_basic:steel', 'trash_kitchen:steel')
    s.at(5.4, 16.0, 0, 'counter_island', 'white')
    for x in (4.2, 13.6): s.table(x, 2.9, 'table_garden', 'black', 'chair_garden', 'black')
    green(s, ('bush', 1.4, 5.2), ('bush', 6.8, 5.2), ('bush', 12.2, 5.2), ('tree_birch', 18.6, 1.5)); L.append(s)

    s = Lot('general_shop', 'Pocket & Daughters', 'shop', 20, 22, 'wall_siding', ('gable', 34, '#8f3f34'), 4200, 1, 'Everything, if you do not mind which one.')
    s.room('shop', 3, 5, 13, 9, 'floor_oak', 'wall_mustard'); s.room('store', 3, 14, 7, 4, 'floor_concrete', 'wall_white'); wcs(s, 'wc', 10, 14, 2, 4); s.room('office', 12, 14, 4, 4, 'floor_pine', 'wall_sage'); s.rooms['shop']['win'] = 'window_tall'
    s.door('x', 9, 5, 'door_glass', 'red'); s.door('x', 8, 14); s.door('x', 11, 14); s.door('x', 13, 14); front(s, 9, 5)
    s.at(13.6, 11.4, 4, 'counter_cafe', 'white'); s.at(11.9, 11.4, 4, 'counter_cafe', 'white')
    for x in (4.2, 5.5): 
        for z, r in ((8.5, 4), (8.98, 0), (11.4, 4), (11.88, 0)): s.at(x, z, r, 'shelf_shop')
    s.row('shop', 'W', 1.0, 'shelf_shop') if 0 else None; s.side('shop', 'E', 2.4, 'shelf_shop'); s.side('shop', 'E', 3.8, 'shelf_shop'); s.at(9.0, 9.2, 0, 'table_side'); s.at(9.0, 9.2, 0, 'vase_flowers', 'coral'); s.side('shop', 'S', .7, 'fridge_family', 'white'); s.side('shop', 'S', 1.7, 'fridge_family', 'white')
    s.side('store', 'S', 1.0, 'shelf_shop'); s.side('store', 'S', 2.4, 'shelf_shop'); s.side('store', 'S', 4.0, 'filing_cabinet') ; s.desk('office', 'S', 1.4, 'oak'); s.side('office', 'E', .8, 'filing_cabinet')
    s.at(5, 3.4, 4, 'bench_park', 'oak'); green(s, ('flower_patch', 4, 4.3), ('flower_patch', 12, 4.3), ('flower_patch', 14, 4.3), ('tree_oak', 17.5, 2.5)); L.append(s)

    s = Lot('clinic', 'Alderwick Clinic', 'clinic', 18, 20, 'wall_white', ('flat', 0, '#cfd6d6'), 5200, 1, 'Two beds, one fish, no nonsense.')
    s.room('wait', 2, 5, 14, 5, 'floor_tile_white', 'wall_white'); s.room('exam1', 2, 10, 5, 5, 'floor_tile_white', 'wall_sage'); s.room('exam2', 7, 10, 5, 5, 'floor_tile_white', 'wall_blue'); s.room('wcx', 12, 10, 4, 5, 'floor_tile_white', 'wall_tile')
    s.door('x', 8, 5, 'door_glass', 'white'); s.door('x', 5, 10); s.door('x', 10, 10); s.door('x', 13, 10); front(s, 8, 5)
    s.at(13.9, 7.6, 6, 'counter_cafe', 'white'); s.side('wait', 'E', 4.3, 'filing_cabinet') ; s.row('wait', 'W', .7, 'chair_dining_padded:sage', .2, 'chair_dining_padded:sage', .2, 'chair_dining_padded:sage', .2, 'chair_dining_padded:sage'); s.at(5.2, 7.4, 0, 'table_side', 'white'); s.at(5.2, 7.4, 0, 'books_stack'); s.side('wait', 'S', 7.4, 'painting_large', 'hills'); s.side('wait', 'N', 4.4, 'chair_dining_padded', 'sage'); s.side('wait', 'N', 5.2, 'plant_fern')
    for r in ('exam1', 'exam2'):
        s.side(r, 'S', 1.6, 'exam_bed', 'mint'); s.side(r, 'S', 4.6, 'filing_cabinet'); s.desk(r, 'W', 1.1, 'white', csw='cream', pc=False) if r == 'exam1' else s.side(r, 'E', 1.4, 'filing_cabinet'); s.side(r, 'N', .8, 'chair_dining_padded', 'cream') if r == 'exam2' else None
    s.row('wcx', 'S', .1, 'toilet_basic', .5, 'sink_bathroom', .6, 'toilet_basic')
    green(s, ('bush', 4, 4.2), ('bush', 12, 4.2), ('bush', 14, 4.2), ('tree_birch', 2.5, 2), ('bench_park', 12.5, 1.6)); L.append(s)

    s = Lot('school', 'Alderwick School', 'school', 24, 22, 'wall_brick', ('gable', 36, '#4f5a48'), 7000, 1, 'One class, all ages, one escaped hamster.')
    s.room('class', 2, 5, 11, 8, 'floor_pine', 'wall_cream'); s.room('hall', 13, 5, 3, 12, 'floor_tile_checker', 'wall_mustard'); s.room('canteen', 16, 5, 6, 6, 'floor_tile_white', 'wall_sage'); s.room('staff', 16, 11, 6, 6, 'floor_carpet_blue', 'wall_white'); s.room('books', 2, 13, 6, 4, 'floor_carpet_cream', 'wall_blue'); s.room('wc1', 8, 13, 5, 4, 'floor_tile_white', 'wall_tile')
    s.rooms['class']['win'] = 'window_tall'; s.gate = [14.5, .4]; s.ground(14, 0, 1, 5)
    s.door('x', 14, 5, 'door_glass', 'green'); s.door('z', 13, 9); s.door('z', 16, 8, 'archway'); s.door('z', 16, 13); s.door('x', 6, 13); s.door('z', 13, 15); s.door('x', 14, 17, 'door_glass', 'green')
    s.side('class', 'W', 3.6, 'lectern_board')
    for i in range(3):
        for j in range(4):
            x, z = 6.0 + 2.1 * i, 6.35 + 1.6 * j; s.at(x, z, 6, 'desk_school', 'oak'); s.at(x + .47, z, 6, 'chair_dining_oak', 'oak')
    s.side('class', 'E', .9, 'bookcase', 'oak')
    s.table(18.3, 7.9, 'table_dining_six', 'white', 'chair_dining_oak', 'white', turn=1); s.row('canteen', 'E', .4, 'counter_plain:white', 'sink_kitchen:white', 'fridge_basic:white', 'trash_kitchen:white')
    s.desk('staff', 'S', 1.6, 'walnut'); s.side('staff', 'S', 3.4, 'filing_cabinet'); s.at(19.8, 12.9, 0, 'sofa_two', 'navy'); s.side('staff', 'E', 4.2, 'bookcase', 'walnut'); s.side('books', 'S', 1.0, 'bookcase', 'white'); s.side('books', 'S', 2.1, 'bookcase', 'white'); s.side('books', 'S', 4.6, 'toy_box'); s.at(4.0, 14.4, 0, 'rug_round', 'sage')
    s.row('wc1', 'S', .2, 'toilet_basic', .5, 'toilet_basic', .5, 'sink_bathroom', .3, 'sink_bathroom')
    s.at(6, 19.6, 0, 'swing_set'); s.at(18, 19.5, 4, 'bench_park', 'oak'); green(s, ('tree_oak', 21.8, 19.8), ('bush', 4, 4.2), ('bush', 7, 4.2), ('bush', 10, 4.2), ('tree_birch', 2.5, 2), ('flower_patch', 18, 4.3), ('flower_patch', 20, 4.3)); L.append(s)

    s = Lot('gym', 'Heave Ho', 'gym', 18, 20, 'wall_navy', ('flat', 0, '#30343c'), 4600, 1, 'Loud music, louder towels.')
    s.room('floor', 2, 5, 14, 7, 'floor_concrete', 'wall_mustard'); s.room('mats', 2, 12, 6, 5, 'floor_pine', 'wall_white'); s.room('change', 8, 12, 5, 5, 'floor_tile_slate', 'wall_tile'); s.room('desk', 13, 12, 3, 5, 'floor_concrete', 'wall_white'); s.rooms['floor']['win'] = 'window_tall'
    s.door('x', 8, 5, 'door_glass', 'black'); s.door('x', 4, 12, 'archway'); s.door('x', 11, 12); s.door('x', 14, 12); front(s, 8, 5)
    for i in range(3): s.side('floor', 'W', 1.2 + 1.7 * i, 'treadmill')
    for i in range(2): s.at(13.9, 6.3 + 0 * i, 6, 'weight_bench') if i == 0 else s.at(13.9, 9.6, 6, 'weight_bench')
    s.at(9.9, 10.2, 4, 'counter_cafe', 'black'); s.at(3.1, 14.6, 0, 'yoga_mat'); s.at(4.6, 14.6, 0, 'yoga_mat'); s.at(6.1, 14.6, 0, 'yoga_mat'); s.side('mats', 'S', 3, 'stereo') if 0 else s.side('mats', 'E', 1.0, 'plant_tall')
    s.row('change', 'S', .1, 'shower_basic', .1, 'shower_basic', .2, 'toilet_basic', .3, 'toilet_basic'); s.side('change', 'W', 1.2, 'sink_bathroom'); s.desk('desk', 'S', 1.2, 'black'); s.side('floor', 'N', 3.6, 'bench_park', 'black') if 0 else None
    green(s, ('bush', 4, 4.2), ('bush', 6, 4.2), ('bush', 11, 4.2), ('bush', 13, 4.2), ('tree_birch', 15.5, 2)); L.append(s)

    s = Lot('library', 'The Quiet House', 'library', 20, 22, 'wall_brick', ('hip', 38, '#3d4a5c'), 5600, 1, 'Four thousand books and a cat that is not here.')
    s.room('reading', 2, 5, 10, 8, 'floor_walnut', 'wall_wood'); s.room('stacks', 12, 5, 6, 8, 'floor_walnut', 'wall_sage'); s.room('art', 2, 13, 8, 5, 'floor_pine', 'wall_white'); s.room('wc', 10, 13, 3, 5, 'floor_tile_white', 'wall_tile'); s.room('office', 13, 13, 5, 5, 'floor_carpet_blue', 'wall_navy'); s.rooms['reading']['win'] = 'window_tall'
    s.door('x', 9, 5, 'door_glass', 'oak'); s.door('z', 12, 9, 'archway'); s.door('x', 5, 13, 'archway'); s.door('x', 10, 13); s.door('x', 15, 13); front(s, 9, 5)
    s.at(9.6, 11.0, 4, 'counter_cafe', 'oak'); s.side('reading', 'W', 1.2, 'bookcase', 'walnut'); s.side('reading', 'W', 2.3, 'bookcase', 'walnut'); s.side('reading', 'W', 5.7, 'bookcase', 'walnut'); s.side('reading', 'W', 4.0, 'fireplace', 'brick')
    s.at(4.9, 8.0, 5, 'armchair_reading', 'rust'); s.at(4.9, 10.2, 7, 'armchair_reading', 'sage'); s.table(8.2, 7.7, 'table_dining_four', 'walnut', 'chair_dining_oak', 'walnut'); s.at(8.2, 7.7, 0, 'books_stack')
    for z in (7.0, 10.6):
        for x in (14.6, 15.62): s.at(x, z, 0, 'bookcase', 'walnut'); s.at(x, z - .36, 4, 'bookcase', 'walnut')
    s.side('stacks', 'E', 4.0, 'armchair_reading', 'navy'); s.side('stacks', 'E', 1.0, 'lamp_floor')
    s.at(4.0, 15.0, 0, 'easel'); s.at(6.0, 15.0, 0, 'easel'); s.side('art', 'S', 2.0, 'easel_display'); s.side('art', 'S', 5.6, 'easel_display'); s.side('art', 'E', 2.4, 'chess_table') if 0 else s.at(8.4, 14.8, 0, 'chess_table'); s.at(8.4, 14.2, 0, 'chair_dining_oak', 'walnut'); s.at(8.4, 15.4, 4, 'chair_dining_oak', 'walnut')
    s.row('wc', 'S', .1, 'toilet_basic', .6, 'sink_bathroom'); s.desk('office', 'S', 1.4, 'walnut'); s.desk('office', 'E', 1.5, 'walnut'); s.side('office', 'W', 3.6, 'filing_cabinet')
    green(s, ('bush', 4, 4.2), ('bush', 6, 4.2), ('bush', 13, 4.2), ('tree_oak', 17, 2.2), ('bench_park', 5, 2.4)); L.append(s)

    s = Lot('town_office', 'Town Office', 'office', 20, 22, 'wall_cream', ('hip', 32, '#5b4a3a'), 6400, 1, 'Forms, stamps, a clock that is nearly right.')
    s.room('lobby', 2, 5, 10, 6, 'floor_stone', 'wall_navy'); s.room('press', 12, 5, 6, 6, 'floor_pine', 'wall_white'); s.room('clerks', 2, 11, 8, 6, 'floor_carpet_blue', 'wall_sage'); s.room('wc', 10, 11, 3, 6, 'floor_tile_white', 'wall_tile'); s.room('mayor', 13, 11, 5, 6, 'floor_walnut', 'wall_wood'); s.rooms['lobby']['win'] = 'window_tall'
    s.door('x', 9, 5, sw='navy'); s.door('z', 12, 8); s.door('x', 3, 11); s.door('x', 10, 11); s.door('x', 14, 11); front(s, 9, 5)
    s.at(5.6, 8.2, 4, 'counter_cafe', 'walnut') ; s.at(7.22, 8.2, 4, 'counter_cafe', 'walnut'); s.side('lobby', 'S', 4.6, 'filing_cabinet'); s.side('lobby', 'W', 2.0, 'bench_park', 'walnut') ; s.side('lobby', 'S', 6.6, 'painting_large', 'hills'); s.side('lobby', 'N', 5.0, 'sculpture', 'bronze')
    s.desk('press', 'E', 1.4, 'white', csw='rust'); s.desk('press', 'E', 4.4, 'white', csw='rust'); s.desk('press', 'N', 1.6, 'white', csw='rust'); s.desk('clerks', 'S', 1.4, 'oak'); s.desk('clerks', 'S', 4.0, 'oak'); s.desk('clerks', 'W', 1.7, 'oak'); s.side('clerks', 'S', 6.2, 'filing_cabinet'); s.side('clerks', 'S', 6.9, 'filing_cabinet')
    s.row('wc', 'S', .1, 'toilet_basic', .5, 'sink_bathroom', .1); s.desk('mayor', 'S', 1.8, 'walnut', csw='charcoal'); s.side('mayor', 'E', 1.4, 'sofa_two', 'navy'); s.side('mayor', 'S', 3.8, 'bookcase', 'walnut'); s.side('mayor', 'W', 1.4, 'painting_small', 'portrait') if 0 else None
    green(s, ('bush', 4, 4.2), ('bush', 6, 4.2), ('bush', 12, 4.2), ('bush', 14, 4.2), ('tree_birch', 3, 2), ('tree_birch', 16.5, 2)); L.append(s)

    # The green: paths cross at 29,21; pond south-west, stage north-east, play corner south-east, old graves north-west.
    s = Lot('green', 'The Green', 'park', 58, 42, 'wall_wood', ('hip', 30, '#3f5b3a'), 0, 1, 'Ducks, gossip, and a stage that remembers better bands.')
    s.gate = [29.5, .4]; s.extra['gates'] = [[29.5, 41.6], [.4, 21.5], [57.6, 21.5]]; s.extra['water'] = [[14.5, 31.5, 8.5, 5.0]]; s.extra['graves'] = [3, 3, 12, 9]
    s.ground(28, 0, 3, 42); s.ground(0, 20, 28, 3); s.ground(31, 20, 27, 3)
    s.room('hut_a', 33, 36, 2, 3, 'floor_concrete', 'wall_tile'); s.room('hut_b', 35, 36, 2, 3, 'floor_concrete', 'wall_tile'); s.door('x', 33, 36); s.door('x', 36, 36)
    for n in 'ab': s.row('hut_' + n, 'S', .1, 'toilet_basic', .3, 'sink_bathroom')
    # stage
    s.ground(42, 4, 10, 6, 'floor_deck'); s.at(47, 7.4, 0, 'stage_mic'); s.at(43.8, 5.4, 0, 'piano_upright', 'walnut') ; s.at(50, 5.8, 0, 'guitar_stand')
    for z in (13.0, 15.6):
        for x in (43.5, 46.2, 48.9, 51.6): s.at(x, z, 4, 'bench_park', 'oak')
    # pond
    s.at(14.5, 25.9, 0, 'pond_dock'); s.at(8, 25.3, 0, 'bench_park', 'white'); s.at(20.5, 25.0, 0, 'bench_park', 'white')
    # the oldest tree, hollow since the lightning; what lives behind its small door is nobody's business
    s.at(3.2, 16.4, 1, 'hollow_oak')
    # play corner and picnic
    s.at(48, 33, 0, 'swing_set'); s.at(52.4, 33, 0, 'swing_set'); s.at(44.2, 31.2, 0, 'toy_box'); s.at(47, 28.4, 0, 'bench_park', 'oak'); s.at(51, 28.4, 0, 'bench_park', 'oak')
    s.table(39.5, 26.6, 'table_garden', 'oak', 'chair_garden', 'oak'); s.table(35.0, 26.6, 'table_garden', 'oak', 'chair_garden', 'oak'); s.at(37.2, 30.2, 0, 'grill'); s.table(41.5, 36.6, 'table_garden', 'oak', 'chair_garden', 'oak')
    s.at(35.5, 14.5, 0, 'chess_table'); s.at(35.5, 13.9, 0, 'chair_garden', 'oak'); s.at(35.5, 15.1, 4, 'chair_garden', 'oak'); s.at(35, 10, 2, 'bench_park', 'oak')
    s.at(20, 12, 6, 'bench_park', 'walnut'); s.at(23, 24.2, 0, 'sculpture', 'stone')
    for i in range(4): s.at(49.0 + 0 * i, 39.2, 0, 'garden_bed') if i == 0 else s.at(49 + 1.9 * i, 39.2, 0, 'garden_bed')
    for x, z in ((3, 1.6), (9, 1.4), (17, 3), (22, 6), (24, 14), (17, 17), (38, 3), (55, 12), (56, 3), (33, 18), (41, 19), (53, 25.4), (54, 37), (26, 28), (25, 36), (20, 39), (8, 39), (2, 36), (2, 27), (39, 40), (45, 40.4)): s.at(x, z, 0, 'tree_oak' if (x * 7 + z) % 3 > 1 else 'tree_birch')
    for x, z in ((26.8, 2), (32.4, 2), (26.8, 40), (32.4, 40), (1.6, 18.6), (1.6, 24.2), (56.4, 18.6), (56.4, 24.4), (40.6, 6), (53.4, 6)): s.at(x, z, 0, 'bush')
    for x, z in ((26.9, 10), (26.9, 14), (32.2, 24.6), (32.2, 32), (12, 19.3), (20, 19.3), (36, 19.3), (48, 19.4), (9, 24), (19, 23.8)): s.at(x, z, 0, 'flower_patch')
    for x, z in ((27.2, 6), (31.8, 13), (27.2, 27), (31.8, 34), (10, 23.6), (22, 19.4), (38, 23.6), (50, 23.6), (41.4, 10.8), (52.6, 10.8)): s.at(x, z, 0, 'lamp_street')
    L.append(s)
    return L
