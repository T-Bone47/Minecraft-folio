import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { facilities, getFacilityById } from "../data/facilities";
import { getTerrainSurfaceY, isFacilityArea } from "../lib/terrainModel";
import {
  COLLABORATION_CENTRE_ID,
  COLLABORATION_STATIONS,
  HANDOFF_STATION_IDS,
  HANDOFF_STATION_TITLES,
  getCollaborationStation,
  isHandoffStation,
} from "../lib/handoff/collaborationStations";
import { PROJECT_HANDOFFS } from "../lib/handoff/projectHandoffRegistry";

const centre = getFacilityById(COLLABORATION_CENTRE_ID);

describe("Frontier Handoff — 3D collaboration centre", () => {
  it("is a canonical campus facility with a flattened pad", () => {
    assert.ok(centre, "the collaboration centre must exist in data/facilities.ts");
    assert.equal(centre!.code, "FAC-06 / HND");
    const [minX, maxX, minZ, maxZ] = centre!.pad;
    const midX = (minX + maxX) / 2;
    const midZ = (minZ + maxZ) / 2;
    assert.ok(isFacilityArea(midX, midZ), "pad centre must be registered as facility area");
    assert.equal(getTerrainSurfaceY(midX, midZ), 0.5);
  });

  it("does not overlap another facility's reserved pad", () => {
    const [minX, maxX, minZ, maxZ] = centre!.pad;
    for (const facility of facilities) {
      if (facility.id === COLLABORATION_CENTRE_ID) continue;
      const [oMinX, oMaxX, oMinZ, oMaxZ] = facility.pad;
      const overlaps =
        minX < oMaxX && maxX > oMinX && minZ < oMaxZ && maxZ > oMinZ;
      assert.equal(overlaps, false, `pad overlaps ${facility.id}`);
    }
  });

  it("declares a walkable entrance rather than sealing the player out", () => {
    const walls = centre!.collision;
    assert.ok(walls.length >= 4);
    const southWall = walls.filter((wall) => wall.minZ >= 3 && wall.maxZ <= 5);
    assert.ok(southWall.length >= 2, "south wall must be split by a doorway");
    const ordered = [...southWall].sort((a, b) => a.minX - b.minX);
    const doorway = ordered[1]!.minX - ordered[0]!.maxX;
    assert.ok(doorway > 2, `doorway should be wider than 2 blocks, got ${doorway}`);
  });

  it("registers exactly seven stations, each unique and opening a real module", () => {
    assert.equal(COLLABORATION_STATIONS.length, 7);
    assert.equal(new Set(HANDOFF_STATION_IDS).size, 7);
    for (const station of COLLABORATION_STATIONS) {
      assert.ok(isHandoffStation(station.id));
      assert.equal(getCollaborationStation(station.id)?.id, station.id);
      assert.ok(station.label.length > 0);
      assert.ok(station.sublabel.length > 0);
      assert.ok(station.route.startsWith("/handoff"));
      assert.equal(HANDOFF_STATION_TITLES[station.id], station.dialogTitle);
    }
    assert.equal(getCollaborationStation("handoff_missing"), null);
  });

  it("keeps every station inside the building footprint and above the floor", () => {
    const [minX, maxX, minZ, maxZ] = centre!.pad;
    for (const station of COLLABORATION_STATIONS) {
      const [x, y, z] = station.localPosition;
      const worldX = centre!.coordinates[0] + x;
      const worldZ = centre!.coordinates[2] + z;
      assert.ok(worldX > minX && worldX < maxX, `${station.id} is outside the pad in x`);
      assert.ok(worldZ > minZ && worldZ < maxZ, `${station.id} is outside the pad in z`);
      assert.ok(y > 0.5 && y < 4, `${station.id} screen height must be reachable`);
    }
  });

  it("covers all three project handovers through the hub station", () => {
    assert.equal(PROJECT_HANDOFFS.length, 3);
    const hub = getCollaborationStation("handoff_hub");
    assert.equal(hub?.route, "/handoff");
  });

  it("marks the centre as reachable from the campus map and tour data", () => {
    assert.equal(facilities.filter((facility) => facility.id === COLLABORATION_CENTRE_ID).length, 1);
    assert.ok(centre!.approachPosition[2] > centre!.coordinates[2], "approach must be outside the entrance");
  });
});
