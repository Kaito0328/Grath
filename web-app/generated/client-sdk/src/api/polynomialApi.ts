/* eslint-disable */
/* tslint:disable */
// --- Auto-generated: client-sdk API classes (polynomial) ---

import * as W from "../wrappers/polynomial";
import { requireTrimmed, withReady } from "./runtime";

// DTOs (serializable shapes). The classes below store these DTOs internally.

export type ExactPolynomialValueDTO = W.ExactPolynomialValueDto;

export type FormattedRootDTO = W.FormattedRootDto;

export type PolynomialRootsDTO = W.PolynomialRootsDto;


// Shared helpers
function requireSafeInteger(n: number, name: string) {
  if (!Number.isSafeInteger(n)) throw new Error(`${name} must be a safe integer`);
  return String(Math.floor(n));
}


export class ExactPolynomialValue {
  private readonly _dto: ExactPolynomialValueDTO;

  private constructor(dto: ExactPolynomialValueDTO) {
    this._dto = dto;
  }

  static fromDTO(dto: ExactPolynomialValueDTO) {
    return new ExactPolynomialValue(dto);
  }

  toDTO(): ExactPolynomialValueDTO {
    return this._dto;
  }

  toString(): string {

    return JSON.stringify(this._dto);

  }




}

export class FormattedRoot {
  private readonly _dto: FormattedRootDTO;

  private constructor(dto: FormattedRootDTO) {
    this._dto = dto;
  }

  static fromDTO(dto: FormattedRootDTO) {
    return new FormattedRoot(dto);
  }

  toDTO(): FormattedRootDTO {
    return this._dto;
  }

  toString(): string {

    return JSON.stringify(this._dto);

  }




}

export class PolynomialRoots {
  private readonly _dto: PolynomialRootsDTO;

  private constructor(dto: PolynomialRootsDTO) {
    this._dto = dto;
  }

  static fromDTO(dto: PolynomialRootsDTO) {
    return new PolynomialRoots(dto);
  }

  toDTO(): PolynomialRootsDTO {
    return this._dto;
  }

  toString(): string {

    return JSON.stringify(this._dto);

  }




}

