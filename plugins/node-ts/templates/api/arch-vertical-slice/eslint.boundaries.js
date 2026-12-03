// Module boundaries (ARCH-001) for the vertical-slice architecture, resolved on real file paths:
// a feature never imports another feature; platform (shared infrastructure) never imports features.
import fs from 'node:fs';
import path from 'node:path';

const SRC = './src';
const featuresDir = path.join(import.meta.dirname, 'src/features');
const featureNames = fs.existsSync(featuresDir)
  ? fs
      .readdirSync(featuresDir, { withFileTypes: true })
      .filter((entry) => entry.isDirectory())
      .map((entry) => entry.name)
  : [];

export const boundaryZones = [
  ...featureNames.map((name) => ({
    target: `${SRC}/features/${name}`,
    from: `${SRC}/features`,
    except: [`./${name}`],
    message: `Feature "${name}" must not import another feature (ARCH-001). Move shared code to src/platform.`,
  })),
  {
    target: `${SRC}/platform`,
    from: `${SRC}/features`,
    message: 'platform must not depend on features (ARCH-001). Features depend on platform.',
  },
];
