import { Head } from '@inertiajs/react';
type Item = {
    id: number;
    code: string;
    name: string;
    stock: number;
    description: string | null;
};

export default function Index({items}: {items: Item[]}){
    return(
        <div className="p-8">
        <Head title="Daftar Barang" />
        <h1 className="mb-4 text-2x1 font-bold">Daftar Barang</h1>


        {items.length === 0 && <p>Belum ada barang.</p>}

        <ul>
            {items.map((item) => (
                <li key={item.id}>
                    {item.code} - {item.name} (stok: {item.stock})
                </li>
            ))}
        </ul>
        </div>

        
    );
}