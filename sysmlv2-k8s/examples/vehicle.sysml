// Vehicle System Model - SysML v2 Textual Notation
// This demonstrates various SysML constructs

package VehicleSystem {
    
    // Part Definitions
    part def Vehicle {
        doc /* The main vehicle assembly */
        
        part engine : Engine[1];
        part transmission : Transmission[1];
        part wheel : Wheel[4];
        
        port fuelPort : FuelPort;
    }
    
    part def Engine {
        doc /* Internal combustion engine */
        
        attribute displacement : Real;
        attribute maxPower : Real;
        
        port fuelIn : ~FuelPort;
        port powerOut : PowerPort;
    }
    
    part def Transmission {
        doc /* Vehicle transmission */
        
        attribute gearCount : Integer;
        
        port powerIn : ~PowerPort;
        port torqueOut : TorquePort;
    }
    
    part def Wheel {
        doc /* Vehicle wheel assembly */
        
        attribute diameter : Real;
    }
    
    // Port Definitions
    port def FuelPort {
        doc /* Fuel transfer interface */
    }
    
    port def PowerPort {
        doc /* Mechanical power interface */
    }
    
    port def TorquePort {
        doc /* Torque output interface */
    }
    
    // Connections
    connection def PowerConnection {
        end source : PowerPort;
        end target : ~PowerPort;
    }
    
    // Requirements
    requirement def FuelEfficiencyReq {
        doc /* The vehicle shall achieve minimum fuel efficiency */
        
        attribute minMpg : Real;
    }
    
    requirement def EmissionsReq {
        doc /* The vehicle shall meet emissions standards */
    }
    
    // Package for usage examples
    package Instances {
        
        // A specific vehicle instance
        part myCar : Vehicle {
            part engine {
                attribute redefines displacement = 2.0;
                attribute redefines maxPower = 150.0;
            }
            
            part wheel {
                attribute redefines diameter = 0.6;
            }
        }
        
        // Requirement usage
        requirement vehicleFuelReq : FuelEfficiencyReq {
            attribute redefines minMpg = 30.0;
        }
    }
}
