import {LitElement} from 'lit';
import {updateWhenLocaleChanges} from '@lit/localize';

export abstract class LocalizedElement extends LitElement {
  protected constructor() {
    super();
    updateWhenLocaleChanges(this);
  }
}
