"use client";
import { useRef } from "react";
import { useFrame } from "@react-three/fiber";
import * as THREE from "three";
import type { QualityProfile } from "@/lib/renderQuality";

/** Decorative emissive blocks stay visible; cap costly dynamic illumination. */
export function WorldRenderBudget({
  quality,
}: {
  quality: QualityProfile;
}) {
  const elapsed = useRef(1);
  // Scratch values reused across frames so the check allocates nothing.
  const lightCache = useRef<Array<{ light: THREE.PointLight; distance: number }>>([]);
  const scratch = useRef(new THREE.Vector3());

  useFrame(
    ({ scene, camera }, delta) => {
      elapsed.current += delta;
      if (elapsed.current < 0.5) return;
      elapsed.current = 0;

      const lights = lightCache.current;
      lights.length = 0;
      const position = scratch.current;
      scene.traverse((object) => {
        if (!(object instanceof THREE.PointLight)) return;
        object.getWorldPosition(position);
        lights.push({
          light: object,
          distance: position.distanceToSquared(camera.position),
        });
      });

      // Sort by distance once, then apply the budget. Sorting with a comparator
      // that measured world positions ran O(n log n) matrix updates per frame
      // and allocated a Vector3 per comparison.
      lights.sort((a, b) => a.distance - b.distance);

      const budget =
        quality.id === "low" || quality.id === "mobile"
          ? 0
          : quality.id === "medium"
            ? 3
            : 6;
      lights.forEach((entry, index) => {
        entry.light.visible = index < budget;
      });
    },
    -1
  );
  return null;
}
