# AMS Hotelier --- PRD 01: Room Master Management

**Dokumen:** Product Requirements Document (PRD)\
**Versi:** 0.1 --- Draft\
**Tanggal:** 26 Desember 2026\
**Status:** Draft untuk review\
**Produk:** AMS Hotelier --- Offline-First Hotel Operations Platform

------------------------------------------------------------------------

## 1. Ringkasan Produk

Room Master Management adalah modul dasar AMS Hotelier untuk mengelola
struktur properti dan inventaris kamar hotel. Modul ini menjadi sumber
data utama bagi Reservation, Front Desk, Occupancy Dashboard,
Housekeeping, dan Maintenance.

AMS Hotelier dirancang sebagai aplikasi desktop offline-first. Setiap hotel
memiliki satu local server sebagai pusat data operasional. Komputer
pengguna terhubung ke server melalui jaringan lokal (LAN), sehingga
operasional inti tetap berjalan ketika koneksi internet terputus.

**Prinsip utama:** - Satu instalasi local server untuk satu properti
hotel pada tahap awal. - Banyak desktop client dapat mengakses data yang
sama melalui LAN. - Data kamar dan perubahan status tersimpan terpusat
pada local server. - Cloud bukan dependensi untuk transaksi operasional
harian. - Setiap perubahan penting memiliki audit trail.

## 2. Tujuan

1.  Menyediakan master data hotel, gedung, lantai, tipe kamar, dan
    kamar.
2.  Menjamin setiap kamar memiliki identitas unik dalam satu properti.
3.  Menyediakan status operasional kamar yang konsisten untuk seluruh
    departemen.
4.  Menjadi dasar validasi ketersediaan kamar pada proses reservasi dan
    check-in.
5.  Mendukung pengelolaan kamar yang tidak dapat dijual sementara,
    misalnya karena perbaikan.
6.  Menyediakan riwayat perubahan data dan status kamar.

## 3. Di Luar Cakupan (Out of Scope)

Fitur berikut tidak termasuk PRD Room Master versi awal: - Pengelolaan
reservasi dan kalender booking secara penuh. - Check-in, check-out,
folio, pembayaran, dan invoice. - Penjadwalan housekeeping secara
penuh. - Work order engineering secara penuh. - Pengaturan harga dinamis
dan revenue management. - Integrasi PMS, POS, channel manager, IoT, dan
payment gateway. - Multi-property dalam satu database operasional.
Arsitektur harus siap dikembangkan, tetapi MVP berfokus pada satu hotel
per local server.

## 4. Pengguna dan Hak Akses

  -----------------------------------------------------------------------
  Role                                Hak akses Room Master
  ----------------------------------- -----------------------------------
  Owner / General Manager             Melihat seluruh data; menyetujui
                                      perubahan kritis bila workflow
                                      approval diaktifkan

  Hotel Manager                       Melihat dan mengelola konfigurasi
                                      kamar sesuai kewenangan

  Front Office Manager                Melihat data kamar; mengelola
                                      status operasional yang diizinkan

  Receptionist                        Melihat daftar, tipe, kapasitas,
                                      dan status kamar; tidak mengubah
                                      konfigurasi master

  Housekeeping Manager                Melihat kamar; memperbarui status
                                      housekeeping sesuai workflow

  Housekeeping Staff                  Melihat kamar dan memperbarui
                                      tugas/status yang ditugaskan

  Engineering Manager                 Melihat kamar; mengelola status
                                      maintenance sesuai izin

  Technician                          Melihat kamar terkait work order

  System Administrator                Mengelola konfigurasi teknis dan
                                      akses; perubahan bisnis tetap
                                      tercatat atas akun pelaku
  -----------------------------------------------------------------------

Hak akses harus berbasis permission, bukan hanya nama role.
Administrator dapat mengatur permission melalui RBAC. Pengguna tidak
boleh menyetujui perubahan yang dibuat sendiri jika aturan approval
diterapkan.

## 5. Struktur Data dan Terminologi

### 5.1 Hierarki properti

`Property → Building → Floor → Room`

Property (hotel) disimpan di tabel `properties`, dan data turunannya
memakai `property_id`. Property dapat memiliki satu atau beberapa gedung. Setiap gedung dapat
memiliki beberapa lantai. Setiap kamar harus terhubung ke satu lantai
dan satu room type.

### 5.2 Data utama

**Property** - Nama properti - Kode properti - Alamat - Zona waktu - Mata
uang - Status aktif

**Building** - Nama/kode gedung - Keterangan - Status aktif

**Floor** - Nama/nomor lantai - Gedung - Urutan tampilan - Status aktif

**Room Type** - Kode tipe kamar - Nama tipe kamar - Deskripsi -
Maksimum dewasa (`max_adults`) - Maksimum anak (`max_children`) -
Kapasitas maksimum (`max_occupancy`) - Jumlah bed dan konfigurasi
bed - Luas kamar (opsional) - Fasilitas/amenities (opsional) - Status
aktif

**Room** - Nomor/kode kamar - Nama tampilan (opsional) - Gedung dan
lantai - Room type - Kapasitas aktual (jika berbeda dan diizinkan) -
Catatan internal - Status operasional - Status housekeeping - Status
maintenance/sellability - Tanggal dibuat dan diperbarui

### 5.3 Prinsip pemisahan status

Jangan menyimpan seluruh kondisi kamar dalam satu field status. Gunakan
dimensi status terpisah agar kondisi tidak saling bertabrakan.

  -----------------------------------------------------------------------
  Dimensi                 Contoh nilai            Makna
  ----------------------- ----------------------- -----------------------
  Occupancy               Vacant, Occupied        Apakah kamar sedang
                                                  ditempati

  Housekeeping            Lihat daftar di bawah   Kondisi kebersihan

  Maintenance             Normal, Out of Service, Kondisi teknis dan
                          Out of Order            kelayakan jual
  -----------------------------------------------------------------------

Nilai status housekeeping mengikuti PRD 04 §5.1: `DIRTY`, `ASSIGNED`,
`CLEANING`, `CLEAN`, `INSPECTION_PENDING`, `INSPECTED`,
`RE_CLEAN_REQUIRED`, dan `ON_HOLD`.

Status ketersediaan untuk dijual sebaiknya dihitung dari beberapa
dimensi tersebut serta reservasi aktif, bukan diedit bebas oleh
pengguna.

**Contoh:** kamar dapat berstatus `Vacant + Clean + Normal`, tetapi
belum tentu tersedia jika sudah memiliki reservasi yang berlaku pada
tanggal yang dipilih.

## 6. Fitur Fungsional

### RM-01 --- Hotel Setup

-   Sistem menyediakan profil hotel untuk instalasi tersebut.
-   Kode properti harus unik.
-   Zona waktu dan mata uang wajib diisi.
-   Perubahan konfigurasi dicatat pada audit log.

### RM-02 --- Building Management

-   Pengguna berizin dapat membuat, melihat, mengubah, dan menonaktifkan
    gedung.
-   Gedung yang masih memiliki lantai/kamar aktif tidak dapat dihapus
    permanen.
-   Kode gedung harus unik dalam satu hotel.

### RM-03 --- Floor Management

-   Pengguna dapat membuat lantai di dalam gedung.
-   Nomor/nama lantai harus unik dalam satu gedung.
-   Lantai yang masih memiliki kamar tidak dapat dihapus permanen.
-   Urutan lantai dapat diatur untuk tampilan.

### RM-04 --- Room Type Management

-   Pengguna dapat mengelola tipe kamar.
-   Kode tipe kamar unik dalam satu hotel.
-   Kapasitas maksimum (`max_occupancy`) minimal satu orang.
-   `max_occupancy` tidak boleh lebih kecil dari `max_adults`.
-   Tipe kamar yang telah digunakan oleh kamar tidak dapat dihapus
    permanen; hanya dapat dinonaktifkan.

### RM-05 --- Room Management

-   Pengguna berizin dapat menambahkan dan mengubah data kamar.
-   Nomor kamar wajib diisi dan unik dalam satu hotel.
-   Setiap kamar harus memiliki gedung, lantai, dan tipe kamar yang
    valid.
-   Kamar dapat diaktifkan atau dinonaktifkan.
-   Kamar yang memiliki riwayat transaksi tidak boleh dihapus permanen.
-   Impor massal CSV dapat dipertimbangkan untuk MVP jika tidak
    mengganggu validasi.

### RM-06 --- Room Status Management

-   Pengguna hanya dapat mengubah dimensi status yang diizinkan
    role-nya.
-   Perubahan status harus mengikuti transisi yang valid.
-   Sistem menyimpan nilai sebelum dan sesudah perubahan.
-   Status `Occupied` tidak boleh diubah menjadi `Vacant` hanya melalui
    edit master; perubahan harus berasal dari proses check-out.
-   Status `Out of Order` atau `Out of Service` harus memiliki alasan
    dan rentang waktu atau tindak lanjut yang jelas.

### RM-07 --- Room List and Filters

Daftar kamar menyediakan: - Pencarian nomor kamar. - Filter gedung dan
lantai. - Filter tipe kamar. - Filter occupancy, housekeeping, dan
maintenance. - Filter aktif/nonaktif. - Pengurutan berdasarkan nomor
kamar, lantai, atau tipe. - Tampilan ringkasan jumlah kamar per status.

### RM-08 --- Room Detail

Halaman detail kamar menampilkan: - Informasi master kamar. - Status
occupancy, housekeeping, dan maintenance. - Riwayat perubahan. - Catatan
internal. - Referensi reservasi aktif atau work order terkait jika modul
tersebut sudah tersedia.

### RM-09 --- Audit Trail

Catat setidaknya: - Pengguna dan role saat aksi dilakukan. -
Tanggal/waktu server. - Jenis aksi dan entitas terkait. - Nilai sebelum
dan sesudah. - Alasan perubahan untuk status kritis. - Identitas
perangkat/client bila tersedia.

Audit trail tidak boleh dapat diedit atau dihapus melalui UI operasional
biasa.

## 7. Aturan Bisnis dan Validasi

1.  Nomor kamar unik dalam satu hotel, termasuk kamar nonaktif.
2.  Kamar harus terhubung ke lantai yang berada di gedung yang valid.
3.  Kamar tidak dapat diaktifkan jika gedung, lantai, atau room type
    tidak aktif.
4.  Data yang sudah dipakai transaksi tidak dihapus permanen; gunakan
    soft delete/deactivation.
5.  Perubahan status kritis harus mencatat alasan.
6.  Status occupancy dikendalikan oleh proses
    reservasi/check-in/check-out, bukan perubahan manual sembarang.
7.  Room availability harus dihitung bersama data reservasi berdasarkan
    tanggal menginap.
8.  Validasi final dilakukan di local server dalam transaksi database
    untuk mencegah dua client menyimpan perubahan yang saling
    bertentangan.
9.  Semua timestamp disimpan konsisten dalam UTC dan ditampilkan menurut
    zona waktu hotel.
10. Perubahan konfigurasi master tidak boleh mengubah histori transaksi
    masa lalu.

## 8. Halaman dan UI

### 8.1 Room Overview

Komponen: - Ringkasan jumlah kamar. - Ringkasan status housekeeping dan
maintenance. - Tabel/list kamar. - Filter dan pencarian. - Tombol tambah
kamar sesuai permission.

### 8.2 Room List

Kolom minimum: - Room Number - Building - Floor - Room Type -
Occupancy - Housekeeping - Maintenance - Active Status - Last Updated

### 8.3 Room Detail

Tab yang disarankan: - Overview - Status - History - Notes

### 8.4 Master Configuration

Submenu: - Hotel Profile - Buildings - Floors - Room Types - Rooms

UI harus mendukung resolusi desktop yang umum digunakan di front desk.
Status harus dibedakan dengan label teks, bukan warna saja.

## 9. Kebutuhan Non-Fungsional

### Offline dan LAN

-   Semua fungsi Room Master tersedia melalui LAN tanpa internet.
-   Local server menjadi sumber data utama.
-   Client harus menampilkan status koneksi ke local server.
-   Jika server tidak dapat dijangkau, UI harus menampilkan kondisi
    read-only/offline secara jelas; jangan menganggap perubahan
    berhasil.
-   Perubahan master data dilakukan melalui API local server, bukan
    akses database langsung dari desktop.

### Konsistensi dan konkurensi

-   Operasi create/update menggunakan transaksi database.
-   Gunakan optimistic concurrency, misalnya `version` atau
    `updated_at`, untuk mendeteksi perubahan yang dibuat client lain.
-   Jika data sudah berubah, tampilkan konflik dan minta pengguna memuat
    ulang sebelum menyimpan.
-   Gunakan constraint database untuk aturan unik.

### Keamanan

-   Autentikasi pengguna.
-   RBAC dan permission per aksi.
-   Koneksi client-server LAN yang diautentikasi.
-   Password disimpan menggunakan password hashing yang sesuai.
-   Audit log untuk perubahan penting.
-   Batasi akses ke backup dan konfigurasi server.

### Backup dan Recovery

-   Backup database lokal terjadwal.
-   Retensi backup dapat dikonfigurasi.
-   Backup dienkripsi bila disimpan di lokasi yang tidak sepenuhnya
    terlindungi.
-   Sediakan prosedur restore dan uji restore secara berkala.
-   Backup tidak boleh bergantung pada koneksi internet.

### Kinerja

Target awal untuk pilot, perlu divalidasi melalui pengujian: -
Pencarian/filter daftar kamar terasa responsif pada data hotel pilot. -
Update status tampil ke client LAN lain dalam beberapa detik. - Operasi
tulis menampilkan konfirmasi hanya setelah server berhasil menyimpan
transaksi.

## 10. Acceptance Criteria

Room Master dianggap memenuhi MVP apabila:

-   [ ] Admin dapat mengatur profil hotel.
-   [ ] Pengguna berizin dapat membuat dan mengubah gedung.
-   [ ] Pengguna berizin dapat membuat dan mengubah lantai.
-   [ ] Pengguna berizin dapat membuat dan mengubah room type.
-   [ ] Pengguna berizin dapat membuat dan mengubah kamar.
-   [ ] Sistem menolak nomor kamar duplikat.
-   [ ] Sistem menolak relasi gedung/lantai/room type yang tidak valid.
-   [ ] Pengguna dapat mencari dan memfilter kamar.
-   [ ] Status occupancy, housekeeping, dan maintenance ditampilkan
    terpisah.
-   [ ] Perubahan status mengikuti permission dan aturan transisi.
-   [ ] Perubahan tercatat di audit trail.
-   [ ] Dua client LAN melihat data terbaru setelah perubahan tersimpan.
-   [ ] Fitur tetap dapat digunakan ketika internet terputus.
-   [ ] UI tidak mengklaim perubahan berhasil jika local server tidak
    dapat dijangkau.
-   [ ] Backup dan restore lokal berhasil diuji.

## 11. Dependensi

Room Master menjadi dependensi bagi: - Reservation Management - Front
Desk - Occupancy Dashboard - Housekeeping - Engineering & Maintenance -
Reporting

Urutan implementasi yang disarankan: 1. Hotel Profile dan konfigurasi
properti. 2. Building dan Floor. 3. Room Type. 4. Room. 5. Room status
dimensions dan audit trail. 6. Room list, filters, dan detail. 7.
Integrasi awal dengan Reservation dan Front Desk.

## 12. Risiko dan Mitigasi

  -----------------------------------------------------------------------
  Risiko                              Mitigasi
  ----------------------------------- -----------------------------------
  Nomor kamar ganda                   Unique constraint di database

  Status kamar tidak konsisten        Pisahkan dimensi status dan
                                      tetapkan sumber perubahan

  Dua client mengubah data bersamaan  Transaction, version check, dan
                                      konflik yang eksplisit

  Local server mati                   UPS, backup, monitoring, dan
                                      recovery procedure

  Pengguna salah mengubah status      RBAC, konfirmasi, alasan, dan audit
                                      trail

  Perubahan master merusak histori    Soft delete dan snapshot data
                                      transaksi

  Scope MVP melebar                   Tunda fitur di luar acceptance
                                      criteria
  -----------------------------------------------------------------------

## 13. Pertanyaan Terbuka untuk Validasi Pilot

Hal berikut perlu dikonfirmasi bersama hotel pilot sebelum desain
database dan UI dibekukan:

1.  Apakah hotel memiliki lebih dari satu gedung?
2.  Apakah penomoran kamar mengikuti pola tertentu, misalnya 101, 102,
    201?
3.  Apakah ada kamar connecting, adjoining, atau kamar yang dapat
    digabung?
4.  Apakah kapasitas dan konfigurasi bed perlu mendukung extra bed?
5.  Siapa yang boleh mengubah status Out of Order?
6.  Apakah perubahan status tertentu memerlukan persetujuan supervisor?
7.  Apakah hotel memerlukan tampilan floor map visual atau cukup tabel
    pada MVP?

## 14. Keputusan yang Direkomendasikan

Untuk MVP, gunakan model sederhana dan kuat: - Satu hotel per local
server. - Satu kamar memiliki satu room type aktif pada satu waktu. -
Hierarki hotel, building, floor, room. - Status occupancy, housekeeping,
dan maintenance dipisahkan. - Local server menjadi sumber kebenaran
data. - Semua perubahan penting diaudit. - Tidak ada hard delete untuk
data yang telah memiliki histori.

------------------------------------------------------------------------

**Dokumen berikutnya:** `PRD-02-Reservation-Management.md`

Dokumen tersebut akan mendefinisikan booking lifecycle, availability
checking, pencegahan double booking, rate plan dasar, cancellation,
no-show, dan hubungan Reservation dengan Room Master.
