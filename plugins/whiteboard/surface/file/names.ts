export const PEN = 2

export const KNOWN: readonly string[] = ['id', 'type', 'x', 'y', 'width', 'height', 'angle', 'groupIds', 'frameId', 'locked', 'strokeColor', 'backgroundColor', 'strokeWidth', 'strokeStyle', 'opacity', 'link', 'points', 'startBinding', 'endBinding', 'startArrowhead', 'endArrowhead', 'elbowed', 'roundness', 'fileId', 'name']
export const TEXT_KNOWN: readonly string[] = ['text', 'originalText', 'fontSize', 'textAlign', 'verticalAlign', 'containerId', 'autoResize', 'lineHeight', 'baseline']
export const DERIVED: readonly string[] = ['version', 'versionNonce', 'updated', 'isDeleted', 'boundElements', 'index', 'seed', 'lastCommittedPoint']

export const USUAL: Readonly<Record<string, string>> = {
  roughness: '0',
  fillStyle: '"solid"',
  fontFamily: '2',
  pressures: '[]',
  simulatePressure: 'true',
  status: '"saved"',
  scale: '[1,1]',
  crop: 'null',
  polygon: 'true',
}
