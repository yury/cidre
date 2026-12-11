//
//  mpsg.h
//  mpsg
//
//  Created by Yury Korolev on 27.12.2022.
//

#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

Class MPS_GRAPH_SINGLE_GATE_RNN_DESCRIPTOR;
Class MPS_GRAPH_LSTM_DESCRIPTOR;
Class MPS_GRAPH_GRU_DESCRIPTOR;

__attribute__((constructor))
static void mpsg_initializer(void)
{
    static int initialized = 0;
    if (!initialized) {
        initialized = 1;

        MPS_GRAPH_SINGLE_GATE_RNN_DESCRIPTOR = NSClassFromString(@"MPSGraphSingleGateRNNDescriptor");
        MPS_GRAPH_GRU_DESCRIPTOR = NSClassFromString(@"MPSGraphGRUDescriptor");
        MPS_GRAPH_LSTM_DESCRIPTOR = NSClassFromString(@"MPSGraphLSTMDescriptor");

    }
}

NS_ASSUME_NONNULL_END
