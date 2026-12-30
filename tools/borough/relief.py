"""Model set pieces in tile coordinates with vertical heights in screen pixels."""

from PIL import Image, ImageDraw


class Relief:
    """Draw faces back to front on the same grid as a ground inlay, with height."""

    def __init__(self, width, height, contact):
        self.image = Image.new("RGBA", (width, height))
        self.origin = width // 2, height - contact
        self.pen = ImageDraw.Draw(self.image)

    def xy(self, x, y, z):
        """Project a vertex, e.g. one storey above the pivot at (0, 0, 192)."""
        return (
            round(self.origin[0] + 56 * (x - y)),
            round(self.origin[1] + 28 * (x + y) - z),
        )

    def face(self, colour, *points):
        """Fill a projected polygon such as three corners of a folded sheet."""
        self.pen.polygon([self.xy(*point) for point in points], colour)

    def line(self, colour, weight, *points):
        """Place highlights or outlines between vertices, e.g. along a rail."""
        self.pen.line([self.xy(*point) for point in points], colour, weight)

    def light(self, point, radius, colour):
        """Place small details on a surface such as rivets or signal lights."""
        x, y = self.xy(*point)
        self.pen.ellipse((x - radius, y - radius, x + radius, y + radius), colour)

    def box(self, colours, xspan, yspan, height):
        """Build a square-edged volume with left, right and top colours."""
        x, u = xspan
        y, v = yspan
        low, high = height
        self.face(colours[0], (x, v, low), (u, v, low), (u, v, high), (x, v, high))
        self.face(colours[1], (u, y, low), (u, v, low), (u, v, high), (u, y, high))
        self.face(colours[2], (x, y, high), (u, y, high), (u, v, high), (x, v, high))
