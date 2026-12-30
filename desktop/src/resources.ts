// The master data screens (PRD 01 §8.4), described as data for one form component.

import type { Row } from "./api";

export type Lookups = Record<string, Row[]>;

export interface Field {
  name: string;
  label: string;
  type: "text" | "textarea" | "number" | "checkbox" | "time" | "select";
  required?: boolean;
  initial?: string | number | boolean;
  /** Fixed choices of a select. */
  options?: [value: string, label: string][];
  /** A select filled from another collection. */
  source?: { path: string; label: (row: Row, lookups: Lookups) => string };
  /** Also a column of the list. */
  column?: boolean;
}

export interface Resource {
  title: string;
  path: string;
  /** One record per property, edited in place, instead of a list. */
  single?: boolean;
  fields: Field[];
  /** Read-only list columns. */
  extraColumns?: { name: string; label: string }[];
}

const active: Field = {
  name: "is_active",
  label: "Aktif",
  type: "checkbox",
  initial: true,
  column: true,
};

const buildingName = (row: Row) => `${row.code} - ${row.name}`;

const floorName = (row: Row, lookups: Lookups) => {
  const building = lookups["/buildings"]?.find((b) => b.id === row.building_id);
  return `${building?.code ?? "?"} / Lantai ${row.name}`;
};

export const resources: Resource[] = [
  {
    title: "Kamar",
    path: "/rooms",
    fields: [
      { name: "room_number", label: "Nomor kamar", type: "text", required: true, column: true },
      {
        name: "floor_id",
        label: "Gedung / lantai",
        type: "select",
        required: true,
        source: { path: "/floors", label: floorName },
        column: true,
      },
      {
        name: "room_type_id",
        label: "Tipe kamar",
        type: "select",
        required: true,
        source: { path: "/room-types", label: buildingName },
        column: true,
      },
      { name: "display_name", label: "Nama tampilan", type: "text" },
      { name: "capacity_override", label: "Kapasitas khusus", type: "number" },
      { name: "internal_notes", label: "Catatan internal", type: "textarea" },
      active,
    ],
    extraColumns: [
      { name: "occupancy_status", label: "Occupancy" },
      { name: "housekeeping_status", label: "Housekeeping" },
      { name: "maintenance_status", label: "Maintenance" },
    ],
  },
  {
    title: "Tipe Kamar",
    path: "/room-types",
    fields: [
      { name: "code", label: "Kode", type: "text", required: true, column: true },
      { name: "name", label: "Nama", type: "text", required: true, column: true },
      { name: "max_adults", label: "Maks. dewasa", type: "number", required: true, initial: 2, column: true },
      { name: "max_children", label: "Maks. anak", type: "number", required: true, initial: 0, column: true },
      { name: "max_occupancy", label: "Maks. penghuni", type: "number", required: true, initial: 2, column: true },
      { name: "bed_configuration", label: "Konfigurasi bed", type: "text" },
      { name: "room_size_sqm", label: "Luas (m²)", type: "number" },
      {
        name: "smoking_policy",
        label: "Kebijakan merokok",
        type: "select",
        required: true,
        initial: "NON_SMOKING",
        options: [
          ["NON_SMOKING", "Dilarang merokok"],
          ["SMOKING_ALLOWED", "Boleh merokok"],
          ["DESIGNATED_AREA_ONLY", "Hanya di area khusus"],
        ],
      },
      { name: "default_view", label: "View", type: "text" },
      { name: "description", label: "Deskripsi", type: "textarea" },
      { name: "is_sellable", label: "Dapat dijual", type: "checkbox", initial: true },
      active,
    ],
  },
  {
    title: "Lantai",
    path: "/floors",
    fields: [
      {
        name: "building_id",
        label: "Gedung",
        type: "select",
        required: true,
        source: { path: "/buildings", label: buildingName },
        column: true,
      },
      { name: "name", label: "Nomor / nama lantai", type: "text", required: true, column: true },
      { name: "display_order", label: "Urutan", type: "number", required: true, initial: 0, column: true },
      active,
    ],
  },
  {
    title: "Gedung",
    path: "/buildings",
    fields: [
      { name: "code", label: "Kode", type: "text", required: true, column: true },
      { name: "name", label: "Nama", type: "text", required: true, column: true },
      { name: "description", label: "Keterangan", type: "textarea" },
      active,
    ],
  },
  {
    title: "Profil Hotel",
    path: "/property",
    single: true,
    fields: [
      { name: "code", label: "Kode properti", type: "text", required: true },
      { name: "name", label: "Nama hotel", type: "text", required: true },
      { name: "address", label: "Alamat", type: "textarea" },
      { name: "timezone", label: "Zona waktu", type: "text", required: true },
      { name: "currency", label: "Mata uang", type: "text", required: true },
      { name: "check_in_time", label: "Jam check-in", type: "time", required: true },
      { name: "check_out_time", label: "Jam check-out", type: "time", required: true },
      { name: "tentative_hold_hours", label: "Hold tentative (jam)", type: "number", required: true },
      { name: "no_show_time", label: "Batas no-show (hari berikutnya)", type: "time", required: true },
      { name: "inspection_required", label: "Inspeksi kamar wajib", type: "checkbox" },
      { name: "stayover_daily", label: "Stayover cleaning harian", type: "checkbox" },
      { name: "block_unpaid_checkout", label: "Blokir checkout belum lunas", type: "checkbox" },
    ],
  },
];
