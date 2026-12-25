"""What item.json says about each raw material. view: turn and height in degrees of the pack picture, None for the usual one."""
ABOUT = {
    'Z02': (38, 52), 'Z03': (38, 52), 'Z06': (38, 52), 'Z04': (30, 62), 'Z05': (30, 62), 'Z07': (30, 60), 'Z09': (28, 55), 'Z08': (10, 38), 'Z10': (0, 30), 'Z11': (12, 55), 'Z12': (14, 72), 'Z13': (28, 26), 'Z14': (40, 70),
    'Z20': (20, 34), 'Z21': (14, 52), 'Z01': (28, 26), 'Y15': (0, 22),
}
ABOUT |= {f'Y{i:02}': (0, 24) for i in range(1, 15)}
