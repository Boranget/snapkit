export type ToolType =
  | 'select'
  | 'rect'
  | 'ellipse'
  | 'line'
  | 'arrow'
  | 'polyline'
  | 'pencil'
  | 'marker'
  | 'text'
  | 'number'
  | 'mosaic'
  | 'blur'
  | 'eraser'

export interface AnnotationShape {
  id: string
  type: ToolType
  points?: number[]
  color: string
  strokeWidth: number
  [key: string]: any
}
