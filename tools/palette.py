"""The one shared 32-colour palette. Enemies are warm, friendly sites are cool blue."""

HEX = {
    "ink": "160d18", "plum": "2b0f1e", "wine": "5a1a2b", "slate": "2e3442",
    "steel": "566072", "grey": "8c97a3", "silver": "c4ced4", "white": "f8f4ea",
    # friendly blues
    "navy": "16305c", "blue": "2a66b0", "sky": "56a5e4", "ice": "b2e2f6",
    # enemy warms
    "blood": "8c1f1c", "red": "d2331f", "orange": "f07a2c", "yellow": "f8cc46",
    "violet": "7c3a9c", "orchid": "c878dc",
    # land
    "pine": "1f3a2c", "forest": "2f5636", "grass": "4d7a3e", "meadow": "6c9648",
    "straw": "c2a452", "soil": "7c5a38", "loam": "5b4030",
    "rock": "7e7268", "stone": "9c8f80", "crag": "574d4b", "sand": "d8c08c",
    # water
    "deep": "1d4a66", "river": "2c6c88", "foam": "6cb0b8",
}
assert len(HEX) == 32
RGB = {k: tuple(int(v[i:i + 2], 16) for i in (0, 2, 4)) for k, v in HEX.items()}


def rgba(name, a=255):
    return (*RGB[name], a)
