import { ADDRESS_CHAINS, ADDRESS_LABELS } from "@/config/generator";
import type { AddressMap } from "@/domain";

export function AddressList({ addresses }: { addresses: AddressMap }) {
  return (
    <div className="addresses" id="addresses" data-testid="addresses">
      {ADDRESS_CHAINS.map((chain) => (
        <div className="address-row" key={chain}>
          <span>{ADDRESS_LABELS[chain]}:</span>
          <code id={`addr-${chain}`} data-testid={`addr-${chain}`}>
            {addresses[chain]}
          </code>
        </div>
      ))}
    </div>
  );
}
