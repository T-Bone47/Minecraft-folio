"use client";

/**
 * ASISH: THE ENGINEERING FRONTIER — FRONTIER HANDOFF
 * 3D Engineering Collaboration Centre.
 *
 * A physical chrome-and-blueprint facility on the campus. Every terminal is
 * wired to a real Handoff module through the HUD station dialog; there is no
 * screen in this building that only pretends to work.
 */

import React, { useEffect, useMemo } from "react";
import * as THREE from "three";
import { useInteractionRegistry } from "@/state/interactionRegistry";
import { worldSound } from "@/lib/audio";
import { getVoxelMaterial, getVoxelSignMaterial } from "@/lib/voxelTextures";
import { FacilityWalls } from "@/components/theme/FacilityWalls";
import {
  COLLABORATION_CENTRE_ID,
  COLLABORATION_STATIONS,
} from "@/lib/handoff/collaborationStations";

interface CollaborationCentreProps {
  position?: [number, number, number];
}

export const CollaborationCentre: React.FC<CollaborationCentreProps> = ({
  position = [-26, 0, -2],
}) => {
  const { registerObject, unregisterObject, openStationModal } = useInteractionRegistry();

  useEffect(() => {
    const registrations = COLLABORATION_STATIONS.map((station) => ({
      id: station.id,
      type: "station" as const,
      label: station.label,
      sublabel: station.sublabel,
      actionPrompt: `[E] OPEN ${station.label}`,
      position: [
        position[0] + station.localPosition[0],
        position[1] + station.localPosition[1],
        position[2] + station.localPosition[2],
      ] as [number, number, number],
      boundsRadius: 3,
      facilityId: COLLABORATION_CENTRE_ID,
      onInteract: () => {
        worldSound.playInspectChime();
        openStationModal(station.id);
      },
    }));

    registrations.forEach(registerObject);
    return () => registrations.forEach((registration) => unregisterObject(registration.id));
  }, [position, registerObject, unregisterObject, openStationModal]);

  const chromeMat = useMemo(() => getVoxelMaterial("chrome_brushed"), []);
  const graphiteMat = useMemo(() => getVoxelMaterial("chrome_graphite"), []);
  const glassMat = useMemo(
    () => getVoxelMaterial("chrome_glass", { transparent: true, opacity: 0.62 }),
    []
  );
  const lightMat = useMemo(
    () => getVoxelMaterial("chrome_light", { emissive: new THREE.Color("#f9cf59"), emissiveIntensity: 1.2 }),
    []
  );
  const signMat = useMemo(
    () => getVoxelSignMaterial("FRONTIER HANDOFF", "WORK WITH ME BEFORE YOU HIRE ME"),
    []
  );

  const stationMaterials = useMemo(
    () =>
      COLLABORATION_STATIONS.map((station) =>
        new THREE.MeshStandardMaterial({
          color: station.accent,
          emissive: new THREE.Color(station.accent),
          emissiveIntensity: 0.55,
          roughness: 0.35,
          metalness: 0.2,
        })
      ),
    []
  );

  return (
    <group position={position} name="frontier-handoff-collaboration-centre">
      {/* Foundation and floor */}
      <mesh position={[0, 0.25, 0]} receiveShadow>
        <boxGeometry args={[12.4, 0.5, 12.4]} />
        <primitive object={chromeMat} attach="material" />
      </mesh>
      <mesh position={[0, 0.56, 0]} receiveShadow>
        <boxGeometry args={[11.4, 0.14, 11.4]} />
        <primitive object={graphiteMat} attach="material" />
      </mesh>

      {/* Collision-matched perimeter walls (same segments the player collides with) */}
      <FacilityWalls id={COLLABORATION_CENTRE_ID} height={4.2} />

      {/* Roof slab and ceiling light strips */}
      <mesh position={[0, 4.55, 0]} castShadow>
        <boxGeometry args={[12.4, 0.4, 12.4]} />
        <primitive object={chromeMat} attach="material" />
      </mesh>
      {[-3, 0, 3].map((x) => (
        <mesh key={`light-${x}`} position={[x, 4.3, 0]}>
          <boxGeometry args={[1.6, 0.08, 8]} />
          <primitive object={lightMat} attach="material" />
        </mesh>
      ))}

      {/* Entrance glazing and the building sign */}
      <mesh position={[0, 2.3, 4.05]} castShadow>
        <boxGeometry args={[7.2, 2.6, 0.12]} />
        <primitive object={glassMat} attach="material" />
      </mesh>
      <mesh position={[0, 4.05, 4.7]}>
        <boxGeometry args={[6.4, 0.9, 0.16]} />
        <primitive object={signMat} attach="material" />
      </mesh>

      {/* Blueprint wall — technical records, not decoration: the archive is the actual ledger */}
      <mesh position={[0, 2.2, -7.55]}>
        <boxGeometry args={[9.6, 2.8, 0.12]} />
        <primitive object={glassMat} attach="material" />
      </mesh>
      {[-3.6, -1.8, 0, 1.8, 3.6].map((x, index) => (
        <mesh key={`blueprint-${x}`} position={[x, 2.2, -7.45]}>
          <boxGeometry args={[1.5, 2.2, 0.04]} />
          <meshStandardMaterial color={index % 2 === 0 ? "#12333f" : "#0e2a33"} roughness={0.9} />
        </mesh>
      ))}

      {/* Chrome engineering table with chairs */}
      <group position={[0, 0, -1.3]}>
        <mesh position={[0, 1.0, 0]} castShadow receiveShadow>
          <boxGeometry args={[3.8, 0.16, 1.5]} />
          <primitive object={chromeMat} attach="material" />
        </mesh>
        {[-1.6, 1.6].map((x) => (
          <mesh key={`leg-a-${x}`} position={[x, 0.5, -0.55]} castShadow>
            <boxGeometry args={[0.16, 0.9, 0.16]} />
            <primitive object={graphiteMat} attach="material" />
          </mesh>
        ))}
        {[-1.6, 1.6].map((x) => (
          <mesh key={`leg-b-${x}`} position={[x, 0.5, 0.55]} castShadow>
            <boxGeometry args={[0.16, 0.9, 0.16]} />
            <primitive object={graphiteMat} attach="material" />
          </mesh>
        ))}
        {[-1.2, 0, 1.2].map((x) => (
          <group key={`seat-${x}`}>
            <mesh position={[x, 0.55, 1.5]} castShadow>
              <boxGeometry args={[0.6, 0.12, 0.6]} />
              <primitive object={graphiteMat} attach="material" />
            </mesh>
            <mesh position={[x, 0.85, 1.78]} castShadow>
              <boxGeometry args={[0.6, 0.6, 0.1]} />
              <primitive object={graphiteMat} attach="material" />
            </mesh>
          </group>
        ))}
      </group>

      {/* The seven stations. Each screen is bound to a real Handoff module. */}
      {COLLABORATION_STATIONS.map((station, index) => {
        const [x, y, z] = station.localPosition;
        const facing = z > 0 ? Math.PI : 0;
        return (
          <group key={station.id} position={[x, 0, z]} rotation={[0, facing, 0]}>
            <mesh position={[0, 0.62, 0]} castShadow receiveShadow>
              <boxGeometry args={[0.95, 1.24, 0.55]} />
              <primitive object={graphiteMat} attach="material" />
            </mesh>
            <mesh position={[0, y - 0.35, 0.29]} rotation={[-0.14, 0, 0]}>
              <planeGeometry args={[0.78, 0.5]} />
              <primitive object={stationMaterials[index]!} attach="material" />
            </mesh>
            <mesh position={[0, y + 0.35, 0.26]}>
              <boxGeometry args={[0.86, 0.14, 0.08]} />
              <primitive object={stationMaterials[index]!} attach="material" />
            </mesh>
          </group>
        );
      })}
    </group>
  );
};
