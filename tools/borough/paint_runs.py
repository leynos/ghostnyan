"""Write paint spans and check deployment before exporting a district."""


def _symbol(material, obstacle):
    """A landing or shaft occupies the cell immediately above a walking surface."""
    if obstacle is not None:
        return obstacle
    return "-" if material in (None, "harbour") else "."


def _encoded_row(row, solids, location, posts):
    """Write walkability while validating each deployment post."""
    y, z = location
    symbols = []
    for x in range(-14, 15):
        symbol = _symbol(row.get(x), solids.get((x, y, z)))
        if z == 0 and (x, y) in posts:
            if symbol != ".":
                raise ValueError(f"deployment requires an open tile at {x, y}")
            symbol = posts[x, y]
        symbols.append(symbol)
    return "".join(symbols)


def _paint_runs(site, row, y, z):
    """Combine adjacent surface cells with matching exposure into one stamp."""
    stamps = []
    x = -14
    while x <= 14:
        end = x + 1
        exposed = (x, y, z) in site.ledges
        while _same_paint_run((site, y, z), row, (x, end), exposed):
            end += 1
        if x in row:
            stamps.append((("+g." if exposed else "g.") + row[x], x, y, z, end - x, 1))
        x = end
    return stamps


def _same_paint_run(level, row, span, exposed):
    """Stop a paint run at a material or cutaway boundary."""
    site, y, z = level
    x, end = span
    if end > 14:
        return False
    if row.get(end) != row.get(x):
        return False
    return ((end, y, z) in site.ledges) == exposed
