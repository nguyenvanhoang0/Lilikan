// Tab của Thư viện do địa chỉ mở (phiếu P-F97): `params` gồm cả `tab` là ID màn.
export interface LibraryArrival {
  readonly params: URLSearchParams;
  // Vừa tới, không phải quay về: đưa dải tab vào khung nhìn.
  readonly fresh: boolean;
}
