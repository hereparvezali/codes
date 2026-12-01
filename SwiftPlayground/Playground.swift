//
//  Playground.swift
//
//  Created by Raaju Pahlowan on 1/12/26.
//


//Stacking_Blocks

var blockLocations = [
    Coordinate(column: 0, row: 0),
    Coordinate(column: 3, row: 3),
    Coordinate(column: 0, row: 3),
    Coordinate(column: 3, row: 0)
]

for coordinate in blockLocations {
    world.place(Block(), at: coordinate)
    for cordinate in 1...4{
        world.place(Block(), at: coordinate)
    }
}
