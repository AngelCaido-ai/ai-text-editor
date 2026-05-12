export type DiffSegmentType = "unchanged" | "added" | "removed";

export interface DiffSegment {
  id: number;
  type: DiffSegmentType;
  value: string;
}

export interface DiffPreviewModel {
  originalSegments: DiffSegment[];
  resultSegments: DiffSegment[];
  hasChanges: boolean;
}

const TOKEN_REGEX = /\s+|[\p{L}\p{N}_]+|[^\s\p{L}\p{N}_]/gu;

export function buildDiffPreview(
  originalText: string,
  resultText: string,
): DiffPreviewModel {
  if (!originalText && !resultText) {
    return {
      originalSegments: [],
      resultSegments: [],
      hasChanges: false,
    };
  }

  const originalTokens = tokenize(originalText);
  const resultTokens = tokenize(resultText);
  const segments = buildSegments(originalTokens, resultTokens);

  return {
    originalSegments: segments.filter((segment) => segment.type !== "added"),
    resultSegments: segments.filter((segment) => segment.type !== "removed"),
    hasChanges: segments.some((segment) => segment.type !== "unchanged"),
  };
}

function tokenize(text: string) {
  return text.match(TOKEN_REGEX) ?? [];
}

function buildSegments(originalTokens: string[], resultTokens: string[]) {
  const matrix = buildLcsMatrix(originalTokens, resultTokens);
  const reversedSegments: DiffSegment[] = [];

  let originalIndex = originalTokens.length;
  let resultIndex = resultTokens.length;

  while (originalIndex > 0 && resultIndex > 0) {
    const originalToken = originalTokens[originalIndex - 1];
    const resultToken = resultTokens[resultIndex - 1];

    if (originalToken === resultToken) {
      reversedSegments.push({
        id: reversedSegments.length,
        type: "unchanged",
        value: originalToken,
      });
      originalIndex -= 1;
      resultIndex -= 1;
      continue;
    }

    if (matrix[originalIndex - 1][resultIndex] >= matrix[originalIndex][resultIndex - 1]) {
      reversedSegments.push({
        id: reversedSegments.length,
        type: "removed",
        value: originalToken,
      });
      originalIndex -= 1;
      continue;
    }

    reversedSegments.push({
      id: reversedSegments.length,
      type: "added",
      value: resultToken,
    });
    resultIndex -= 1;
  }

  while (originalIndex > 0) {
    reversedSegments.push({
      id: reversedSegments.length,
      type: "removed",
      value: originalTokens[originalIndex - 1],
    });
    originalIndex -= 1;
  }

  while (resultIndex > 0) {
    reversedSegments.push({
      id: reversedSegments.length,
      type: "added",
      value: resultTokens[resultIndex - 1],
    });
    resultIndex -= 1;
  }

  return mergeSegments(reversedSegments.reverse());
}

function buildLcsMatrix(originalTokens: string[], resultTokens: string[]) {
  const rowCount = originalTokens.length + 1;
  const columnCount = resultTokens.length + 1;
  const matrix = Array.from({ length: rowCount }, () =>
    Array.from<number>({ length: columnCount }).fill(0),
  );

  for (let originalIndex = 1; originalIndex < rowCount; originalIndex += 1) {
    for (let resultIndex = 1; resultIndex < columnCount; resultIndex += 1) {
      if (originalTokens[originalIndex - 1] === resultTokens[resultIndex - 1]) {
        matrix[originalIndex][resultIndex] = matrix[originalIndex - 1][resultIndex - 1] + 1;
        continue;
      }

      matrix[originalIndex][resultIndex] = Math.max(
        matrix[originalIndex - 1][resultIndex],
        matrix[originalIndex][resultIndex - 1],
      );
    }
  }

  return matrix;
}

function mergeSegments(segments: DiffSegment[]) {
  return segments.reduce<DiffSegment[]>((accumulator, segment) => {
    const lastSegment = accumulator[accumulator.length - 1];

    if (lastSegment && lastSegment.type === segment.type) {
      lastSegment.value += segment.value;
      return accumulator;
    }

    accumulator.push({
      id: accumulator.length,
      type: segment.type,
      value: segment.value,
    });
    return accumulator;
  }, []);
}
