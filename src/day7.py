from typing import Any

import re

import z3


def main():
    s = z3.Solver()
    variables = {}
    data = open("7.txt", "r").read()
    for line in data.split("\n"):
        if 'is at' in line:
            label, x, y = re.findall("(\\w+) is at (\\d+),(\\d+)", line)[0]
            ensure_var(label, variables)
            v_x, v_y = variables[label]
            s.add(v_x == int(x))
            s.add(v_y == int(y))
        elif 'from' in line:
            a, dx, dy, b = re.findall("(\\w+) is ([+\\-]\\d+),([+\\-]\\d+) from (\\w+)", line)[0]
            ensure_var(a, variables)
            ensure_var(b, variables)
            a_x, a_y = variables[a]
            b_x, b_y = variables[b]
            s.add(a_x == b_x + int(dx))
            s.add(a_y == b_y + int(dy))
        elif 'between' in line:
            a, b, c = re.findall("(\\w+) is between (\\w+) and (\\w+)", line)[0]
            ensure_var(a, variables)
            ensure_var(b, variables)
            ensure_var(c, variables)
            a_x, a_y = variables[a]
            b_x, b_y = variables[b]
            c_x, c_y = variables[c]
            s.add(a_x == b_x + (c_x - b_x) / 2)
            s.add(a_y == b_y + (c_y - b_y) / 2)
    print(s.check())
    model = s.model()
    sx, sy = variables['SHOVEL']
    print(f"Part1: {model[sx]},{model[sy]}")
    xx, xy = variables['X']
    print(f"Part2: {model[xx]},{model[xy]}")


def ensure_var(src, variables: dict[Any, Any]):
    if src not in variables:
        vx = z3.Real(f"{src}_x")
        vy = z3.Real(f"{src}_y")
        variables[src] = (vx, vy)


main()
