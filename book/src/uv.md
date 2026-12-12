# UV mapping

Every shape comes with a map for placing an image on its surface.
[Build a model](bake.md), open the GLB in a 3D editor and assign an image
using the first UV channel (`TEXCOORD_0`). The same map is available on
shapes with named or default [materials](material.md). Puppet exports
surface properties and coordinates. Assign the image in your editor.

U runs from 0 on the left of the image to 1 on the right. V runs from
0 at the top to 1 at the bottom. Each shape uses its own unit square.
[Moving, rotating or scaling](spatial.md) the shape leaves its UVs in place
on the surface. Wide or stretched shapes can stretch the image.

## Plane and box

A [plane](plane.md) uses the whole image. Its top edge lies at local −Z.
Set `rotation_x: 90` and look at the wall from +Z to see the image upright.

A [box](box.md) uses six equal cells. Try a 768 × 512 image for a cube
to give each face a 256 × 256 square. The cells keep their sizes for a
rectangular box. On each vertical face the top edge points up (+Y).
On the top face the top of the image points toward −Z, and on the
bottom face it points toward +Z.

![Plane with U running right and V down. Box with front, right and back above left, top and bottom.](uv-flat.svg)

## Prism

A [prism](prism.md) follows the same grid as a box. Its triangular ends
occupy the front and back cells. The peak moves with the ridge, in opposite
directions on the two ends. The right and left slopes fill the side cells
with the ridge at the top of each. The base uses the bottom cell.
The top cell stays empty.

## Extruded polygon

On an [extruded polygon](extruded-polygon.md), the sides share the upper
half of the image. U follows distance around the outline with a seam at
the first point. The bottom and top faces fit the lower left and lower
right quarters respectively. Each face uses its X and Z bounds, with
the same orientation as the corresponding box face.

## Round shapes

The left and right edges of the image meet at the [back](coordinates.md#round-shapes)
of the curved surface. Match the colors along those edges to hide the seam.
A full turn runs from back to left to front to right and back again.
On a ring with four segments these directions fall at U = 0, ¼, ½, ¾ and 1.
With an odd segment count the center of the image falls between two corners.

![Cylinder side above two ends. Sphere split at the equator. Capsule with a straight band between the hemispheres.](uv-round.svg)

### Cylinder

The side of a [cylinder](cylinder.md) occupies the upper half. The top
and bottom polygons fit inside the lower left and lower right circles.
Each circle has a radius of ¼ of the image width and height. The ends
face the same way as the top and bottom of a box. A cone leaves the
missing end's area empty. Each side triangle at the tip ends halfway
across its segment, leaving gaps between adjacent tips on the map.

### Sphere and capsule

On a [sphere](sphere.md), the equator runs across the middle of the image.
Each step in latitude takes the same amount of image height. Near the poles,
each triangle ends halfway across its segment. Keep details such as eyes
near the equator to avoid pinching.

A [capsule](capsule.md) divides the image height in proportion to the
distance along its surface. Each curved end spans a quarter circle of
length π × radius / 2. The middle spans `height - 2 × radius`. For example,
with radius 1 and height 4, the middle takes 2 / (π + 2), about 39% of
the image height. At height 2 the middle disappears and the map matches
the sphere exactly.

### Torus

On a [torus](torus.md), U goes around the hole. The top and bottom edges
of the image meet on the inner wall. Moving down the image, you cross the
top of the tube at V = ¼, the outside at ½ and the underside at ¾.
Place a stripe across the middle of the image to wrap it around the outer rim.

## Limits

The maps have no padding between regions. Filtering can blend adjacent
colors, especially at a distance. Keep important details away from the
edges. The source language has no image paths or manual UV controls.
