export enum FormRowLayout {
  /** Fixed label column, control aligned to the end and stretched. */
  Form = 'form',
  /** Label column in a grid, control aligned to the start. */
  Property = 'property',
  /** Tall settings card row with the control at the end. */
  Setting = 'setting',
  /** Narrow panels: the label takes the free space, the control keeps its natural width. */
  Compact = 'compact',
}
